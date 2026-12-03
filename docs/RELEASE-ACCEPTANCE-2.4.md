# 2.4.0 native release acceptance
Keep 2.1.1 installed as fallback and use a disposable copy of a real instance. Do not publish a stable release before completing these checks.
- Microsoft: first sign-in, cancel, expiry during long downloads, remembered account restart and switching. Verify Minecraft profile entitlement using registered application. Do not put credentials in logs or support reports.
- Import: resource packs, FOV, keybinds, config, worlds, mods, independent version/loader binding; compare source files before/after.
- Download: offline start, interrupted connection, wrong SHA-1, full disk, read-only directory, existing valid files unchanged. Verify repair doesn't start Minecraft.
- Modrinth: install/update with dependencies, duplicate IDs, wrong version, archived/disabled mods, unsupported thumbnails.
- Config: corrupted current settings, valid backup, oversized file, denied save; portable restore and rollback; original instance preserved.
- Watchdog: leave launcher open, normal exit, crash, unresponsive window, quiet game; no automatic kill. Cleanup removes only old partial transfer files.
- Core: all supported Fabric versions with/without Sodium, Smart GC off/on, GPU timing off/on, unsupported OpenGL timer capability, safe-mode retry and equivalent gameplay benchmarks.
- Updates: controlled test release, verify digest, interruption/tamper rejection, new binary self-test, handover, restart from existing shortcut, manual fallback to previous installation. Durable handover and post-start automatic rollback are not completed.
- GUI: all eight languages, minimum window size, 85–130% zoom, no clipping in mod pagination; test native Windows 11 rendering.
- Public release: explicit approval, Microsoft application approval, code signing decision and reproducible package checks.
