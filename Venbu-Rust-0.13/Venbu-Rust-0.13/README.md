# Venbu 0.3 — źródła, Windows x64
Uruchom BUILD.bat po instalacji Rust MSVC i Visual Studio Build Tools. Nie skompilowano ani nie uruchomiono w środowisku autora.

Nowe: samodzielny mechanizm pobierania Minecraft 1.21.4 i Fabric, Java 21 z Adoptium, kontrola hashy, równoległe pobieranie assetów, uruchamianie Java z RAM i G1GC, profile options.txt z kopią, log gry, pobieranie wybranych modów z Modrinth, logowanie device-code Microsoft/Xbox/Minecraft. Wymagany własny publiczny OAuth client ID z uprawnieniami Xbox/Minecraft; brak zatwierdzonego ID, logowanie niezweryfikowane. Token w pamięci, brak trwałego logowania. Nie instaluj modów do istniejącego zestawu automatycznie. Brak pełnego resolvera zależności, testów kompatybilności, Venbu Core, benchmarków, instalatora i aktualizacji. Brak gwarancji FPS. Tylko Windows x64, Fabric 1.21.4. Profile zmieniają jakość grafiki. Porównuj przy identycznych ustawieniach. Kod eksperymentalny; używaj osobnej instancji i kopii danych.

## 0.4
Pełny import wskazanego folderu gry do nowej, izolowanej instancji. Kopiuje także niestandardowe katalogi, wersje, mapy i konfiguracje; pomija dowiązania, pliki wykonywalne i typowe nazwy plików uwierzytelniania. Filtr nazw nie gwarantuje wykrycia sekretów wewnątrz dowolnych konfiguracji: wybieraj wyłącznie zaufany folder gry, nie katalog konta użytkownika. Importowane wersje są archiwizowane, silnik nadal uruchamia Fabric 1.21.4. Nie uruchamiaj nieznanych modów. Dodano strumieniowe haszowanie cache i dodatkowe ustawienia grafiki. Brak kompilacji i testów Windows. Venbu Core, benchmarki i pełny resolver zależności nadal niegotowe.

## 0.5 Smart Performance
Smart RAM odczytuje pamięć Windows przez GlobalMemoryStatusEx, liczy pliki JAR i ogranicza heap według wolnej pamięci. Ręczny limit również podlega ograniczeniu. G1 domyślnie, opcjonalny generacyjny ZGC Java 21 do porównania; nie jest automatycznie benchmarkowany. Audyt odczytuje identyfikatory Fabric i wykrywa duplikaty, nie rozwiązuje pełnych zależności ani konfliktów mixin. Pobieranie zasobów strumieniowe z weryfikacją SHA1; Java ZIP nadal pobierany do pamięci. Dodano testy jednostkowe heurystyki RAM (nieuruchomione). Brak kompilatora Rust w środowisku autora. Venbu Core, benchmarki FPS i instalator nadal niezaimplementowane. Nie potwierdzono poprawy FPS.

## 0.6 / Core 0.2
BUILD.bat wymaga JDK 21, Gradle 8.12 oraz Rust i C++ Build Tools. Buduje mod, następnie osadza JAR w EXE. Launcher instaluje go przed startem Fabric 1.21.4. Profil Maximum FPS włącza adaptacyjne cząsteczki, cienie i zasięg renderowania encji (zmiana jakości); inne profile tylko pomiary. Metryki w venbu-game.log. Nie są to optymalizacje algorytmów chunków, HUD ani pamięci Minecrafta. Nie wykonano pełnej kompilacji ani testów zgodności. Nie ma gotowego EXE/JAR.

## 0.7 / Core 0.3
Pomiar FPS uwzględnia wszystkie klatki okna; 1% i 0,1% low liczone z najwolniejszych próbek (bufor 4096). Raport GC i heap co 10 s aktywnej gry. Parametry JVM odczytywane raz, nie co klatkę. Test syntetyczny FrameTest przeszedł w JDK 21. Nie jest to pełny benchmark gry. Smart Chunks i Smart HUD nadal nie mają autorskich optymalizacji; wymagają profilowania i testów z Sodium. Pełny build Rust/Fabric nie został wykonany.

## 0.8 Multi-version preview
Dynamic official version catalog, Vanilla/Fabric choice, Java major from metadata (fallback 8), version-specific client and native directories, isolated instances outside default Fabric 1.21.4. Core and previous graphical profile only on 1.21.4 (Core Fabric only). Modrinth query uses selected version. Legacy argument support is partial; virtual assets, historical OS rules and Java availability need testing. Forge/NeoForge/Quilt not implemented. No compilation or runtime verification performed. Imported instance remains default only; other versions use separate dirs.

## 0.9
Experimental Quilt stable loader metadata and launch profile support. Not compiled. Forge/NeoForge, historical asset layouts and multi-version Core remain incomplete.

## 0.10 — eksperymentalna obsługa Forge i NeoForge
- Nowe opcje modloaderów oraz filtrowanie zestawu modów według loadera.
- Pobieranie oficjalnego instalatora, próba instalacji klienta i odczyt profilu. Jeśli instalator nie obsługuje argumentu --installClient, trzeba ręcznie wskazać katalog runtime w jego GUI.
- Mapowanie starszych zasobów virtual oraz resources, obsługa legacy minecraftArguments z profilu loadera.
- Nie testowano kompilacji ani uruchamiania. Nie jest to pełna kompatybilność: procesory, starsze formaty Forge, reguły bibliotek i zależności modów mogą wymagać poprawek. Venbu Core nadal wyłącznie Fabric 1.21.4.

## 0.11
Per-version/loader instance selection is shared by launch, import, mod listing, audit and installation. Optional Fabric Core builds can be produced with core/build-version.ps1 using explicit Minecraft and Yarn versions. This is a build mechanism, not proof of source compatibility: versions with changed APIs require adapters. No automatic Core injection for Quilt, Forge, NeoForge or Vanilla. FrameController unit test passed on Java 21. Rust and Gradle are unavailable in the build environment; full compilation and actual game launches remain unverified.

## 0.12 compatibility changes
Library inheritance overrides by Maven group/artifact/classifier; Maven extension syntax; quoted legacy arguments; missing asset index fallback; Quilt prerelease fallback; Forge installer GUI fallback; logging configuration download. Three Rust unit tests added. Rust compiler unavailable in authoring environment: tests and Windows launches not executed. Full compatibility remains unverified, particularly pre-installer Forge, historical clients and NeoForge version numbering.

## 0.13 — incremental performance work
- Mapping-independent adaptive policy for particles, shadows, entity distance and memory pressure telemetry.
- Asset download workers capped at eight.
- Standalone Java FrameTest and PolicyTest passed. No Minecraft integration or Rust compilation performed.
- Smart Chunks/HUD, full cross-version Core, dependency resolver and hardware-specific optimization remain incomplete. Memory pressure is telemetry, not a GC optimization.

## 0.14
Centered, scrollable minimalist UI with larger controls, consistent dark violet theme, package-derived version label and continued repaint during asynchronous operations. Hardware-aware asset download concurrency and logical CPU reporting. Modrinth dependency resolver checks required versions, known incompatibilities and SHA1, stages downloads before replacing an empty mods directory; no backtracking or full conflict guarantees. Adaptive Core checks options on level changes or every 250 ms, rather than every frame. Smart Chunks/HUD rely on compatible third-party optimization mods where available; no custom chunk/HUD algorithm yet. Minecraft authentication remains pending approval. Game runtime and FPS effects remain unverified.

## 0.15 Performance Update
- Smart Chunks: opt-in Maximum FPS adapts vanilla chunk rebuild mode from NEARBY to PLAYER_AFFECTED only at sustained pressure; no simulation change or custom chunk scheduler.
- Smart HUD: experimental 100 ms right-side F3 text cache in singleplayer, no modification to gameplay HUD. Rendering/entities keep reversible controls. Frame controller follows refresh rate, game FPS limit and vsync, resets on target changes.
- Smart Memory: extra system reserve on higher-RAM systems, GC pressure telemetry; no forced GC. JVM flags depend on Java version and heap.
- Fast Launch/Cache: verified version metadata cache, streamed SHA256-checked Java archives staged before publication, dynamic asset work queue and per-download temporary filenames. Assets still hash-checked. No bypass of authentication.
- Resolver: trial selection of up to five compatible root releases, excludes roots that cannot resolve required dependencies or declared conflicts; not full backtracking, no guarantee of mixin compatibility.
- Hardware summary: CPU/GPU names from Windows CIM on a worker thread; all adapters listed, no active-GPU determination. Existing GUI retained.
- Core integration targets Fabric 1.21.4 only. Runtime, benchmarks, F3 cache, chunk changes and full launcher compatibility require game testing. No measured FPS improvement yet.

## 0.16 Multi-Version (development branch)
- Pin Fabric Loom to 1.9.2 and generate a mapping-specific source adapter for Minecraft 1.21.1 (ParticlesMode package).
- Independent CI matrix for 1.21.1, 1.21.3, 1.21.4. Validate exact version metadata and Mixin class presence inside each built JAR.
- Multi-version Windows package includes the original EXE and version-specific Core JARs in core-versions beside it; the launcher already selects the exact Minecraft version.
- Build success is not a game runtime test. Forge, NeoForge, Quilt, and older/newer Fabric versions are not claimed to support these Core binaries.

## 0.17 Compatibility and Launch Diagnostics (development)
- Live stage-specific launch status in the existing GUI and error messages identify the last stage.
- Reject ambiguous multi-loader configuration and unsafe library path components.
- Legacy loader argument strings replace vanilla legacy arguments without appending redundant modern loader arguments.
- Added deterministic tests for path validation and argument merge behavior.
- These improvements are not proof that all Forge, NeoForge, Quilt or legacy releases work. Full game tests still require a valid Minecraft login.

## 0.18 Update System (development)
- Optional startup checks and manual check in Settings, using the official repository's latest stable GitHub Release endpoint.
- Strict numeric version comparisons, exact repository/asset URL, HTTPS redirect restrictions, GitHub asset SHA-256 and length verification, bounded streamed downloads.
- Verified ZIP staged to LOCALAPPDATA/Venbu/updates; launcher never automatically executes or overwrites the installed EXE. User extracts after closing the application.
- CI builds a release-ready ZIP and SHA-256 sidecar, but does not publish releases or alter repository visibility.
- The repository is private; unauthenticated release checks cannot work until a public distribution endpoint exists. Do not embed GitHub access tokens. SHA-256 is integrity verification, not independent code signing.

## 0.19 Diagnostics and repair
- Repair prepares official game/runtime/loader files and checks available hashes without logging in, launching Minecraft or editing options/mods. Forge installer may still display its own UI. It is not a full integrity guarantee for generated loader files.
- Classifies common JVM, Mixin, graphics and mod resolution errors locally from a bounded log tail; does not display raw credentials or upload logs. Previous game log retained where possible.
- Adds strict SHA1 metadata checks and case-insensitive comparison.

## 0.20 Instance management
- Create a new isolated instance for the selected version/loader without deleting the former directory.
- Reversible .jar.disabled toggles restricted to the active mods directory with collision checks.
- Explicit backup of selected options/server-list files and top-level JARs, not worlds or arbitrary config files. Backups are local and exclude account databases. Close Minecraft before managing its files.

## 0.21 Side-by-side update installation
- User-initiated installation from a verified GitHub release ZIP to a new version-specific local directory. Strict file allowlist, extraction size bounds, no traversal or overwrite of existing versions. Explicit button starts the new launcher and closes the old one. Does not change old shortcuts or delete the previous installation. The existing EXE remains a rollback option. Independent publisher signing is still outstanding; no silent execution or installation.

## 0.22 Core compatibility expansion
- CI candidates now include Minecraft 1.20.6, 1.21 and 1.21.2 alongside 1.21.1, 1.21.3 and 1.21.4. All use Java 21. Compatibility is not asserted until CI and in-game tests pass.
- Mapping adapter for older ParticlesMode package. Core JAR installation validates exact Minecraft metadata. Known previously managed Core binaries can be replaced with a retained backup; unrelated or untracked modified binaries are not overwritten. First upgrade from older launchers may require manually moving their Core JAR out of mods.

## 0.23 Adaptive stability
- Reset frame history on world changes and pauses over two seconds. Restore quality after five healthy windows even if FPS is capped at the target. Clear stale metrics on reset. Experimental F3 cache now opt-in via JVM property venbu.experimentalHudCache (off by default); regular gameplay HUD untouched. Adds synthetic recovery/stall regression tests; actual FPS improvements need in-game measurement.

## 0.24 Account safety
- Device flow uses only XboxLive.signin, no offline refresh token, and rejects redirects on authentication endpoints. Bounded polling and timeouts, stage-specific HTTP diagnostics without raw response bodies, valid client ID/profile format and session expiry checks. Explicit local logout. Sessions remain in memory; no persistent login or Microsoft-side revocation. Official Microsoft/Xbox/Minecraft account restrictions continue to apply. Minecraft authentication approval remains outstanding.

## 0.25 UI refinement
- Consistent section hierarchy, responsive tab widths, improved typography and contrast, selected instance mod count and enabled/disabled indicators, distinct status panel with activity spinner. UI remains egui and does not add a background service. Visual testing at different DPI and window sizes is still required.

## 0.26 Automatic update preparation
Optional automatic download and side-by-side installation after a successful update check. Default off. Prepared versions are rechecked byte for byte against the verified archive before reuse. No silent execution, no admin privileges and no replacement of the currently running EXE. The user explicitly starts the new version. Public stable release assets are still required.

## 0.27 Instance snapshots
Manual local snapshots of worlds, mods, config, resource/shader packs and selected settings. Close Minecraft first; live snapshots are not guaranteed consistent. No recursive links, bounded depth/bytes/file count, partial copies removed on errors, session.lock and obvious secret filenames skipped. Config files can still contain private data: do not publish snapshots. No automatic deletion or restore; restore manually with the game closed. Automatic scheduling remains outstanding.

## 0.28 Migration refinement
Allowlisted game data import into a new directory, including worlds, mods, config and packs. Recognizes common nested minecraft directories, asks the user to select a specific folder when multiple candidates exist. No launcher account databases, runtimes or executables copied; no links, bounded size/depth. Imported mod JARs remain executable code when Minecraft runs, so import only trusted mods. Configs may contain private data and stay local. Import associates the result with the version/loader chosen at start.

## 0.29 Security regression checks
Reject Windows reserved device names in validated metadata paths and reparse points in prepared update folders. Added synthetic ZIP layout, traversal, tamper and extra DLL tests. These are targeted local safeguards, not a comprehensive security audit or publisher signature verification.

## 0.30 Benchmark reporting
Local bounded parsing of periodic Core telemetry, numeric-only CSV export, mean window FPS, tail FPS, p95 frame time and heap usage. These are averages of sampled windows, not whole-session percentiles. BENCHMARK.md defines a controlled A/B protocol. No real performance result is claimed, and no data is sent remotely.

## 0.31 Download integrity and rollback
Verified replacements preserve the previous file until the new file is moved into place, with rollback on rename failure. Maven coordinates must resolve to validated paths, and cached loader libraries are rehashed using stored checksums. Local checksum caches are not publisher signatures. Tests exercise replacement and rollback without network access.

## 0.32 Settings recovery
Staged settings writes with a previous valid JSON copy, bounded loading and explicit recovery notice. Invalid values are normalized on startup. Corrupt originals are preserved under recovery filenames rather than silently deleted. Account tokens are not serialized. Concurrent independent launcher processes are not supported.

## 0.33 Runtime archive safety
Bounded ZIP extraction rejects invalid paths, symlink entries, duplicate file names and reparse points. Uses staged replacement for extracted files. Java archives have a compressed size limit and runtime discovery is bounded, preferring bin/java.exe. Existing runtimes still require real launch testing; the strict archive path policy may reject unusual archive layouts.

## 0.40 Windows installer
Inno Setup per-user x64 installer with optional desktop shortcut, Start menu entry and uninstaller. CI builds the installer and runs a silent installation/uninstallation smoke test without launching Minecraft. Game data in LocalAppData/Venbu is intentionally preserved. Installer is unsigned until a trusted publisher signing workflow is configured. No Store submission yet.

## 0.45 MSIX distribution preparation
Build-MSIX.ps1 generates a full-trust desktop MSIX candidate with original V monogram tile assets. CI uses a test identity and outputs an unsigned package; the real Partner Center identity and publisher must be supplied before submission. Package-identity builds disable the GitHub updater so Store servicing controls updates. Runtime behavior under MSIX must be tested separately. Do not install an unsigned test package by disabling Windows protections.

## 0.75 Beta stability
Single-process launcher mutex protects shared settings and runtime preparation, allowing a brief handoff when restarting. Static graphics profiles are opt-in and reversible; preserve VSync, frame cap and simulation distance. Profile restoration and staged writes are tested. Detect early game process exits before reporting a successful spawn; this is not a full game readiness check. Close Minecraft before managing its files.

## 0.90 Release candidate checks
The real compiled EXE supports a no-network --self-test exit-code check. CI exercises the binary, full portable package and installed executable, validating embedded and external Core metadata/class headers and default configuration serialization. It does not launch Minecraft or exercise GUI rendering. CI also embeds and exports resolved Rust dependency license metadata and available notice files for review. This is not a complete legal or supply-chain audit; third-party obligations still need verification.

## 1.0.0 candidate
Final candidate version, not a released stable build. Before explicitly starting a prepared update, reverify the release archive and the extracted files again. CI records artifact hashes and exact commit/run identity with external verification flags deliberately false. The manual release checklist and Store submission instructions remain binding for publication. No authentication bypass, auto-publish or false certification claim.
