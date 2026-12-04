"""Fail-closed release gate for the actual Windows x64 dependency graph.
The full unfiltered RustSec report is always retained. The only narrowly
reviewed non-Windows exception is the two quick-xml 0.30.0 advisories, and only
if Cargo proves that exact package is absent from the Windows graph.
"""
import json
import pathlib
import sys
import unittest

NON_WINDOWS_XML = {
    ("RUSTSEC-2026-0194", "quick-xml", "0.30.0"),
    ("RUSTSEC-2026-0195", "quick-xml", "0.30.0"),
}


def require(condition, message):
    if not condition:
        raise ValueError(message)


def identity(package):
    return package["name"], package["version"], package["source"]


def graph(metadata):
    resolve = metadata["resolve"]
    packages = {p["id"]: p for p in metadata["packages"]}
    nodes = {n["id"]: n for n in resolve["nodes"]}
    root = resolve["root"]
    require(root in nodes and root in packages, "Missing launcher root")
    require(packages[root]["name"] == "venbu-launcher", "Unexpected workspace root")
    stack = [root]
    seen = set()
    while stack:
        current = stack.pop()
        if current in seen:
            continue
        require(current in nodes and current in packages, "Incomplete resolved dependency graph")
        seen.add(current)
        stack.extend(d["pkg"] for d in nodes[current]["deps"])
    return identity(packages[root]), {identity(packages[p]) for p in seen}


def evaluate(report, all_metadata, windows_metadata, status):
    require(status in (0, 1), f"Unexpected cargo audit exit status {status}")
    require(report["database"]["advisory-count"] > 0, "Missing RustSec database")
    require(not report["settings"]["ignore"], "Unexpected audit ignores")
    require(not report["settings"]["target_arch"] and not report["settings"]["target_os"],
            "Expected full, unfiltered RustSec report")
    findings = report["vulnerabilities"]
    entries = findings["list"]
    require(findings["count"] == len(entries), "Inconsistent vulnerability count")
    require(findings["found"] == bool(entries), "Inconsistent audit outcome")
    require(status == (1 if entries else 0), "Audit failed for an unexpected reason")
    full_root, full = graph(all_metadata)
    win_root, windows = graph(windows_metadata)
    require(full_root == win_root and windows <= full, "Dependency graph mismatch")
    require(any(p[0] == "zip" and p[1] == "9.9.0" for p in windows), "Expected patched ZIP dependency absent")
    blocking, other_platform = [], []
    for finding in entries:
        pkg = identity(finding["package"])
        advisory = finding["advisory"]["id"]
        require(finding["advisory"]["package"] == pkg[0], "Advisory package mismatch")
        require(pkg in full, f"Reported dependency absent from full graph: {pkg}")
        item = {"id": advisory, "name": pkg[0], "version": pkg[1], "source": pkg[2]}
        # Do not suppress a finding for Windows or a new/unreviewed advisory.
        if (advisory, pkg[0], pkg[1]) in NON_WINDOWS_XML and pkg not in windows:
            other_platform.append(item)
        else:
            blocking.append(item)
    return {
        "target": "x86_64-pc-windows-msvc",
        "full_dependencies": len(full),
        "windows_dependencies": len(windows),
        "blocking": blocking,
        "reviewed_non_windows_only": other_platform,
        "warnings": report["warnings"],
    }


class GateTests(unittest.TestCase):
    def metadata(self, xml):
        root = {"id": "launcher", "name": "venbu-launcher", "version": "2.9.20", "source": None}
        zip_pkg = {"id": "zip", "name": "zip", "version": "9.9.0", "source": "registry"}
        old_xml = {"id": "xml", "name": "quick-xml", "version": "0.30.0", "source": "registry"}
        return {"packages": [root, zip_pkg, old_xml], "resolve": {"root": "launcher", "nodes": [
            {"id": "launcher", "deps": [{"pkg": "zip"}] + ([{"pkg": "xml"}] if xml else [])},
            {"id": "zip", "deps": []}, {"id": "xml", "deps": []}
        ]}}

    def report(self, advisory="RUSTSEC-2026-0194"):
        return {"database": {"advisory-count": 1}, "settings": {"ignore": [], "target_arch": [], "target_os": []},
                "vulnerabilities": {"found": True, "count": 1, "list": [{
                    "advisory": {"id": advisory, "package": "quick-xml"},
                    "package": {"name": "quick-xml", "version": "0.30.0", "source": "registry"}
                }]}, "warnings": {}}

    def test_exact_reviewed_non_windows(self):
        result = evaluate(self.report(), self.metadata(True), self.metadata(False), 1)
        self.assertEqual(len(result["reviewed_non_windows_only"]), 1)
        self.assertFalse(result["blocking"])

    def test_present_on_windows_is_blocked(self):
        self.assertEqual(len(evaluate(self.report(), self.metadata(True), self.metadata(True), 1)["blocking"]), 1)

    def test_unknown_advisory_is_blocked_even_off_target(self):
        self.assertEqual(len(evaluate(self.report("RUSTSEC-2099-9999"), self.metadata(True), self.metadata(False), 1)["blocking"]), 1)

    def test_audit_error_and_incomplete_graph_are_blocked(self):
        with self.assertRaises(ValueError):
            evaluate(self.report(), self.metadata(True), self.metadata(False), 2)
        with self.assertRaises(ValueError):
            evaluate(self.report(), self.metadata(True), self.metadata(False), 0)
        broken = self.metadata(True)
        broken["resolve"]["nodes"].pop()
        with self.assertRaises(ValueError):
            evaluate(self.report(), self.metadata(True), broken, 1)


def main():
    directory = pathlib.Path(sys.argv[1])
    read = lambda name: json.loads((directory / name).read_text(encoding="utf-8-sig"))
    result = evaluate(read("cargo-audit.json"), read("cargo-dependencies.json"),
                      read("cargo-dependencies-windows-x64.json"), int(sys.argv[2]))
    (directory / "windows-audit-verdict.json").write_text(json.dumps(result, indent=2), encoding="utf-8")
    print(json.dumps({k: v for k, v in result.items() if k != "warnings"}, indent=2))
    if result["blocking"]:
        raise SystemExit("Release blocked: unresolved advisories")
    print("Windows x64 vulnerability gate passed. Review full report and informational warnings separately.")


if __name__ == "__main__":
    if sys.argv[1:] == ["--self-test"]:
        unittest.main(argv=[sys.argv[0]])
    else:
        main()
