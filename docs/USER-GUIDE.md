# Venbu user guide (development)
1. Use the standalone `Venbu-Setup-2.0.0-x64.exe` from an approved GitHub Release when published. During installation, optionally select the desktop shortcut (selected by default). CI test artifacts are ZIP-wrapped and need extraction; the public EXE release asset itself does not. Extract the full portable ZIP, retaining core-versions next to the executable. Verify the source and SHA-256; a checksum is not a publisher signature.
2. Launch Venbu. The game catalog loads from Mojang. Select a game version and loader. Core is optional and only provided for supported Fabric targets.
3. Sign in using the official Microsoft device authorization page. Never give the code or password to another person. If Minecraft Services denies access, check application approval, account restrictions and entitlement; do not bypass them.
4. Choose a performance profile and RAM settings. Custom preserves graphics options. Use the game folder button to locate instance data.
5. In Mods, you can add the suggested FPS set to an existing mods directory. Venbu checks the active mods and adds compatible files while preserving existing files and disabled mods. Close Minecraft before toggling files or making backups.
6. In Settings, inspect logs, verify official files, export numeric Core samples to CSV, and check releases. Standalone installations check for releases at startup and show a top banner if a compatible newer verified release exists. Select Update and restart to prepare and launch the new side-by-side version. Store packages use Store servicing. Existing desktop and Start menu shortcuts may still refer to the original installation; the side-by-side restart does not replace them.
7. For help, report launcher version, game version, loader, reproduction steps and sanitized errors. Do not include tokens or unreviewed logs.

Performance Center: open Diagnostics and select the session comparison. Current and previous logs are shown as FPS/p95 curves. Compare identical game conditions; relative sample positions are not aligned wall-clock times. Exports remain local.

Core modules: settings include individual toggles for particles, shadows, chunk mode and entity range; safe mode disables adaptive options and metric collection at next launch. Optional render() wall-time profiling is not input latency or GPU time.

Smart Chunks is experimental and off by default. It budgets vanilla chunk uploads in singleplayer gameplay only. Learned module ordering uses the previous matching session's metrics; the auto-recovery switch allows one retry after a nonzero early exit with active Core logic disabled and a separate failed-start log.

For import, close the source game, select its actual instance/game folder, then check venbu-import-report.txt in the new instance. If the launcher contains multiple instances, select each separately. FOV, key bindings, resource pack selection, graphics and mod config are copied as files without transformation; runtime and account credentials are not reused. Archived mod sets remain visible but are not active. The MODY page uses page buttons instead of scrolling.

MODY opens the current version. Use the back arrow to browse other version folders. Unknown or unsupported version metadata is listed separately. Other-version browsing is read-only; select that game version in Graj to manage its active mods.

For a launch blocked by a known duplicate or exact version mismatch, disable the conflicting mod in the corresponding instance. Unknown metadata is not treated as a definite conflict. Smart Chunks remains opt-in, singleplayer-only, and disabled with alternative renderers.

## Interface language and browser sign-in
Select English, Polish, German, French, Spanish, Italian, Portuguese or Turkish in Settings. Language is saved immediately. Sign in opens the official Microsoft verification page; copy the displayed code into that page and complete sign-in. The launcher waits asynchronously, verifies the Minecraft profile and supports cancellation. No passwords are entered in Venbu.

## 2.1 candidate
Use Browse Modrinth in the active version's Mods screen. Search filters by game version and loader. Install includes required dependencies; Update installed requires an identified existing project and preserves its old JAR. Close Minecraft before mod changes. Dependency audit is advisory for embedded dependencies. Settings can remember short-lived sessions with Windows DPAPI (off by default), isolate version folders, and scale the GUI. A portable settings backup can be exported into an existing user-managed synchronized folder; no account tokens are exported. Updates are verified and self-tested before launching the new executable.

## Preventive tools (2.4.0)
Tools includes system readiness, old partial-download cleanup and a fixed-category support report. Close Minecraft before changes. GPU timing and automatic GC selection are opt-in under Core settings. Keep the launcher open for advisory process/window monitoring. The previous installation remains available if an update fails; post-launch automatic rollback is not yet implemented.

## Discord and update startup recovery
Enable Discord Rich Presence in Settings and provide the registered Discord application ID. The local desktop client must be running; launcher activity only. Updates preserve the previous executable and use a startup readiness handshake on compatible versions. If startup fails before readiness, the previous version is restarted. Existing shortcuts are not redirected permanently yet.

## Recent development candidates (2.9.18)
The Settings page includes Profiles / Themes and Packs / Shaders. Exported profiles omit account credentials; Modrinth manifests identify exact recognized versions. The Mods workspace provides a local .mrpack preview and installer for required client JAR files plus supported top-level configuration and ZIP pack overrides. Unsupported manifest entries and existing-file collisions are rejected. Loader version selection remains independent. The launcher does not provide hosted Venbu Cloud synchronization. Notification history is session-only. These are development features; consult public release notes before relying on them.
