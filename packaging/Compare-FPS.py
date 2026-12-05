"""Compare repeat local sessions from non-sensitive VENBU_METRICS records.
This is a measurement tool, not a result or a substitute for controlled conditions.
It emits session aggregates only, never raw logs, usernames, addresses or tokens.
"""
import argparse
import json
import math
from pathlib import Path
import statistics
import sys
import unittest

LIMIT = 64 * 1024 * 1024
MIN_SECONDS = 60
FIELDS = ("fps", "p95_ms", "low1_fps", "low01_fps", "frames", "window_ns", "stutters")

def parse(line):
    if "VENBU_METRICS " not in line:
        return None
    data = {}
    raw = line.split("VENBU_METRICS ", 1)[1].split("]]>", 1)[0].strip()
    for field in raw.split():
        key, sep, value = field.partition("=")
        if not sep or key not in FIELDS:
            continue
        if key in data:
            raise ValueError("Duplicate metric field")
        n = float(value)
        if not math.isfinite(n) or n < 0:
            raise ValueError("Invalid metric field")
        data[key] = n
    if not all(k in data for k in FIELDS):
        raise ValueError("Incomplete metric sample")
    if (not 0 < data["window_ns"] <= 100_000_000_000 or
        not 0 < data["frames"] <= 100_000_000 or
        data["frames"] % 1 or data["stutters"] % 1 or data["stutters"] > data["frames"] or
        not 0 < data["p95_ms"] <= 2000 or
        any(not 0 < data[k] <= 100000 for k in ("fps", "low1_fps", "low01_fps"))):
        raise ValueError("Out-of-range metric")
    actual = data["frames"] * 1e9 / data["window_ns"]
    if abs(actual - data["fps"]) > max(0.1, actual * 0.02):
        raise ValueError("FPS does not match frame count and duration")
    return data

def aggregate(rows):
    if not rows:
        raise ValueError("No measured windows")
    seconds = sum(r["window_ns"] for r in rows) / 1e9
    if seconds < MIN_SECONDS:
        raise ValueError("At least 60 seconds of measured gameplay per session")
    return {
        "seconds": seconds,
        "fps": sum(r["frames"] for r in rows) / seconds,
        "mean_window_p95_ms": statistics.mean(r["p95_ms"] for r in rows),
        "mean_window_low1_fps": statistics.mean(r["low1_fps"] for r in rows),
        "mean_window_low01_fps": statistics.mean(r["low01_fps"] for r in rows),
        "stutters_per_min": sum(r["stutters"] for r in rows) * 60 / seconds,
    }

def load(path):
    path = Path(path)
    if not path.is_file() or path.stat().st_size > LIMIT:
        raise ValueError("Invalid or oversized log")
    with path.open(encoding="utf-8", errors="replace") as f:
        return aggregate([sample for line in f if (sample := parse(line)) is not None])

def compare(base, candidate):
    return {
        k: {"baseline_median": statistics.median(r[k] for r in base),
            "candidate_median": statistics.median(r[k] for r in candidate),
            "change_percent": (
                100 * (statistics.median(r[k] for r in candidate) /
                       statistics.median(r[k] for r in base) - 1)
                if statistics.median(r[k] for r in base) else None)}
        for k in base[0] if k != "seconds"
    }

def regression_gate(comparison, tolerance=5.0):
    if not 0 <= tolerance <= 25:
        raise ValueError("Tolerance must be between 0 and 25 percent")
    failures = []
    for key in ("fps", "mean_window_low1_fps", "mean_window_low01_fps"):
        change = comparison[key]["change_percent"]
        if change is None or change < -tolerance:
            failures.append(key)
    change = comparison["mean_window_p95_ms"]["change_percent"]
    if change is None or change > tolerance:
        failures.append("mean_window_p95_ms")
    return failures

class Tests(unittest.TestCase):
    def test_gate(self):
        a = dict(seconds=60, fps=100, mean_window_low1_fps=100,
                 mean_window_low01_fps=100, mean_window_p95_ms=10, stutters_per_min=0)
        b = dict(a, fps=90, mean_window_p95_ms=12)
        self.assertEqual(regression_gate(compare([a]*3, [a]*3)), [])
        self.assertEqual(regression_gate(compare([a]*3, [b]*3)), ["fps", "mean_window_p95_ms"])

    def test_measured_aggregate(self):
        line = "VENBU_METRICS fps=100 p95_ms=10 low1_fps=99 low01_fps=90 frames=300 window_ns=3000000000 stutters=0"
        r = parse(line)
        self.assertEqual(aggregate([r] * 20)["fps"], 100)
        with self.assertRaises(ValueError):
            aggregate([r])
        with self.assertRaises(ValueError):
            parse(line.replace("fps=100", "fps=200"))
        self.assertIsNone(parse("not a metric"))
    def test_zero_baseline(self):
        a = {"seconds": 60, "stutters_per_min": 0}
        self.assertIsNone(compare([a] * 3, [a] * 3)["stutters_per_min"]["change_percent"])

if __name__ == "__main__":
    if "--self-test" in sys.argv:
        unittest.main(argv=[sys.argv[0]])
    else:
        ap = argparse.ArgumentParser(description=__doc__)
        ap.add_argument("--baseline", nargs="+", required=True)
        ap.add_argument("--candidate", nargs="+", required=True)
        ap.add_argument("--scenario", required=True, help="Short non-sensitive scenario identifier")
        ap.add_argument("--gate", type=float, default=None, help="Fail if median regression exceeds this percent")
        args = ap.parse_args()
        paths = [Path(p).resolve() for p in args.baseline + args.candidate]
        if len(args.baseline) < 3 or len(args.candidate) < 3 or len(set(paths)) != len(paths):
            ap.error("Provide at least three distinct recorded sessions per version")
        if not 1 <= len(args.scenario) <= 80:
            ap.error("Scenario identifier must be 1–80 characters")
        base = [load(p) for p in args.baseline]
        candidate = [load(p) for p in args.candidate]
        comparison = compare(base, candidate)
        failures = regression_gate(comparison, args.gate) if args.gate is not None else []
        print(json.dumps({"scenario": args.scenario, "baseline": base, "candidate": candidate,
                          "comparison": comparison, "gate_failures": failures,
                          "limitations": "Same world, route, mods, settings and hardware must be verified by the operator. Window low metrics are means, not whole-session percentiles."},
                         indent=2, allow_nan=False))

        if failures:
            sys.exit(1)
