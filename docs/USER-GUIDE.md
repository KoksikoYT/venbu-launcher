# Venbu user guide (development)
1. Use the standalone `Venbu-Setup-1.0.5-x64.exe` from an approved GitHub Release when published. During installation, optionally select the desktop shortcut (selected by default). CI test artifacts are ZIP-wrapped and need extraction; the public EXE release asset itself does not. Extract the full portable ZIP, retaining core-versions next to the executable. Verify the source and SHA-256; a checksum is not a publisher signature.
2. Launch Venbu. The game catalog loads from Mojang. Select a game version and loader. Core is optional and only provided for supported Fabric targets.
3. Sign in using the official Microsoft device authorization page. Never give the code or password to another person. If Minecraft Services denies access, check application approval, account restrictions and entitlement; do not bypass them.
4. Choose a performance profile and RAM settings. Custom preserves graphics options. Use the game folder button to locate instance data.
5. In Mods, you can add the suggested FPS set to an existing mods directory. Venbu checks the active mods and adds compatible files while preserving existing files and disabled mods. Close Minecraft before toggling files or making backups.
6. In Settings, inspect logs, verify official files, export numeric Core samples to CSV, and check releases. Updates for standalone installs are prepared side-by-side; Store packages use Store servicing.
7. For help, report launcher version, game version, loader, reproduction steps and sanitized errors. Do not include tokens or unreviewed logs.
