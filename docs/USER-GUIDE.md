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

Performance Center shows chunk upload counts and sampled render-thread CPU time when available, plus a heuristic heap trend warning. CPU time does not measure GPU load. Smart Chunks remains experimental and singleplayer-only.

### Interfejs 2.1
Start zawiera wybór gry, modloadera, profilu, instancji, konto i przycisk Graj. Mody są odrębnym widokiem z powrotem do Start; zmiana instancji została przeniesiona do Ustawienia → Instancje. Ekrany ustawień i narzędzi mają podzakładki. Lista importów jest stronicowana. Core pozostaje w wersji 1.0.0.

### 2.1.2: sesja i biblioteki
Zaloguj się raz po aktualizacji. Token odświeżania jest szyfrowany przez Windows DPAPI dla aktualnego użytkownika. Przy uruchomieniu Venbu i przed wygaśnięciem sesji aplikacja próbuje uzyskać nowe tokeny. Wyloguj usuwa zapis lokalny. Microsoft nadal może wymagać ponownego logowania. Mody → Napraw zależności sprawdza typowe wymagane biblioteki Fabric i pobiera brakujące z Modrinth; podczas pobierania wysyła sumy SHA-1 aktywnych modów. W Ustawienia → Wydajność można włączyć automatyczne doinstalowanie przed startem. Nie zastępuje aktywnych modów i nie włącza wyłączonych. Nie rozwiązuje wszystkich przedziałów wersji ani nieznanych zależności.

### 2.1.4 — odzyskiwanie importu
Zamknij Minecraft. Ustawienia → Instancje → Uzupełnij import (mody, paczki, bindy), następnie wskaż pierwotny folder gry (można także wskazać podfolder mods danej wersji). Program kopiuje brakujące pliki, pozostawia istniejące konfiguracje i światy, odtwarza bindy i listę paczek z kopią options.txt. Zestawy Fabric są wybierane zgodnie z wersją Minecraft; foldery pozostają w pierwotnej strukturze. Jeśli istnieje kilka zestawów dla jednej wersji, wybierz właściwy w Mody → Zestaw. Kopie tej samej wersji lub konfliktujące identyfikatory nie są uruchamiane podwójnie. Nie każda funkcja innego launchera jest samodzielnym modem; funkcje wbudowane w obcego klienta nie mogą zostać automatycznie odtworzone. Forge/Quilt/NeoForge używają na razie głównego folderu mods.
