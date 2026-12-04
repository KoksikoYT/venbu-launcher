# Targeted release reliability review — 2.9.16 candidate

Scope: updater receipt validation, retained EXE, installer lifecycle, Core/JVM feature selection and package self-test. This is a targeted source review, not a complete security audit or runtime certification.

## Changes and evidence
- Retained old EXE checksum is checked by the isolated Windows persistence smoke test. Tampered copies, oversized receipt files and unexpected receipt fields are rejected.
- Installer CI now reinstalls over the isolated install and verifies a user-created sentinel survives both reinstall and uninstall. Existing installer checks cover shortcuts and the package self-test.
- Shared Core target list reduces drift. Matrix tests distinguish mapped Fabric Core from JVM-only and legacy modes, and check GC flag selection for Java 8/17/21/25.
- Candidate CI remains read-only with no automatic release publication.

## Open release gates
- Run a genuine rollback from one verified, installed release to another, including retained Core resources and settings/account continuity. Synthetic old EXE tests do not establish this.
- Verify login with a legitimate entitled account and approved application registration; test actual gameplay across Vanilla/Fabric/Quilt/Forge/NeoForge on selected supported game and Java versions.
- Measure frame-time and FPS using identical hardware, settings, worlds and mod sets. CI does not establish a performance advantage.
- Review dependencies, installer signing, Windows SmartScreen, update source authenticity, filesystem races and failure recovery. Complete a separate full code review before a stable release.
- Verify real display layouts, custom themes, input handling, import/modpack behavior and resource pack/shader compatibility.
