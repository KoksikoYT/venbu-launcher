# Release gates
- [ ] Successful Windows CI on the exact candidate commit, including all six Core builds, Rust/Java tests and installer/MSIX packaging.
- [ ] Real Windows 10/11 GUI smoke tests, high-DPI check, installation/uninstallation and clean/upgrade scenarios.
- [ ] Approved project OAuth application and legitimate-account authentication (including expired/declined/restricted account cases).
- [ ] Real launches: Vanilla, Fabric and supported Core targets; Forge, NeoForge and Quilt on explicitly advertised versions.
- [ ] Import, mod toggle, file repair, snapshots/restore, updater verification and rollback tests with actual instances.
- [ ] Controlled performance tests following BENCHMARK.md; no unmeasured comparative marketing claims.
- [ ] Review exact Cargo.lock advisory report, Gradle advisories, third-party notices, privacy and security; resolve release-blocking findings.
- [ ] Real Partner Center identity, unsigned candidate rebuilt with it, package validation and Store certification. For standalone distribution, trusted publisher signing.
- [ ] Publish only after owner approves release; no automatic release or tag from CI.

### 2.9.16 additional release gates
See [targeted reliability review](AUDIT-2.9.16.md). A successful CI run is not proof of actual game compatibility, FPS gains, production rollback or signing.

See [3.0 final acceptance and benchmark protocol](FINAL-ACCEPTANCE-3.0.md) for the remaining runtime evidence. Dependency inventory is an input to advisory review, not proof of vulnerability-free software.
