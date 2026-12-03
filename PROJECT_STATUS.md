# Venbu Launcher 2.0.0 — stan projektu

**1 grudnia 2026 r.** · Gałąź robocza `develop/1.0-polish` · Docelowa platforma Windows x64

Venbu 1.0.5 jest kandydatem do wydania. W tej aktualizacji poprawiono parser starszych argumentów gry, zapis i odzyskiwanie ustawień oraz sygnalizowanie błędów w interfejsie. Wersja pakietu pozostaje zgodna z [manifestem launchera](Venbu-Rust-0.13/Venbu-Rust-0.13/Cargo.toml).

## Zaimplementowane funkcje

- **Biblioteka modów w 1.0.5.** Skanowanie odczytuje aktywne i wyłączone pliki JAR również w podfolderach `mods`. Widok pokazuje ścieżki względne i pozwala filtrować zestawy według podfolderu. Dopiero osobna operacja aktywuje wybrany zestaw. Skan ma limity 40 poziomów, 150 000 wpisów i 10 000 modów. [Biblioteka modów](Venbu-Rust-0.13/Venbu-Rust-0.13/src/mod_library.rs)
- **Import i kopie.** Wybrany katalog gry pozostaje przypisany po zmianie wersji lub loadera. Import rozpoznaje zagnieżdżone zestawy, zachowuje stan wyłączonych JAR-ów i wymaga wyboru przy niejednoznacznym dopasowaniu. Pakiet FPS można scalić z istniejącymi modami. Kopia zapasowa zachowuje także podfoldery i wyłączone mody. [Zestawy](Venbu-Rust-0.13/Venbu-Rust-0.13/src/mod_sets.rs) · [Kopie instancji](Venbu-Rust-0.13/Venbu-Rust-0.13/src/instances.rs)
- **Gra i wydajność.** Launcher udostępnia katalog gry, logowanie Microsoft kodem urządzenia, wybór wersji i loadera oraz profile pamięci i grafiki. Opcjonalny Venbu Core 0.3.0 mierzy czas klatek i dostosowuje wybrane ustawienia renderowania. Dla Fabric powstają osobne JAR-y dla 1.20.6, 1.21 i 1.21.1–1.21.4. [Silnik launchera](Venbu-Rust-0.13/Venbu-Rust-0.13/src/engine.rs) · [Konfiguracja Core](Venbu-Rust-0.13/Venbu-Rust-0.13/core/build.gradle)
- **Obsługa instalacji.** Interfejs Rust/egui ma osobne widoki gry, modów, ustawień, narzędzi i aktualizacji. Dostępne są diagnostyka logów, raporty z pomiarów oraz przygotowanie zweryfikowanej aktualizacji obok dotychczasowej instalacji. [Interfejs](Venbu-Rust-0.13/Venbu-Rust-0.13/src/main.rs) · [Aktualizator](Venbu-Rust-0.13/Venbu-Rust-0.13/src/updater.rs)

## Środowisko i sposób budowania

W przygotowanej chmurze działają Debian 13 x86-64, Rust i Cargo 1.100.1, Temurin JDK 21.0.13.1 oraz Gradle 8.12. Skrypt instalacyjny maszyny to `/workspace/venbu-toolchain/setup.sh`, a polecenie aktywacji powłoki to `source /workspace/venbu-toolchain/activate.sh`.

Katalog źródeł to `Venbu-Rust-0.13/Venbu-Rust-0.13`. Najpierw należy ukończyć `gradle -p core clean build` z Fabric Loom 1.9.2 i Fabric Loader 0.16.10. Dopiero wtedy Cargo może osadzić gotowy `core/build/libs/venbu-core-0.3.0.jar` dla Minecrafta 1.21.4. Pełny pakiet Windows umieszcza sześć wersji Core w katalogu `core-versions` obok pliku EXE. [Workflow Windows](.github/workflows/venbu-ci.yml)

## Wyniki weryfikacji

| Środowisko | Wykonane sprawdzenie | Wynik |
| --- | --- | --- |
| Chmura, Linux | Przyrostowy build Gradle offline dla Core 1.21.4 | Build zakończony pomyślnie. Gradle wykorzystał aktualny JAR z pamięci podręcznej projektu. |
| Chmura, JDK 21 | Samodzielne programy `FrameTest` i `PolicyTest` | Oba przeszły. Są uruchamiane osobno od zadania Gradle `test`. |
| Chmura, Rust | `cargo test --all-targets` | 50 zaliczonych, 0 błędów, 0 pominiętych. Trzy nowe testy regresji odtworzyły błędy przed poprawką. Obejmują m.in. skan podfolderów, kopie wyłączonych modów, import, aktualizacje i odzyskiwanie ustawień. |
| Chmura, Linux | `cargo build --locked` i `venbu-launcher --self-test` | Build i autotest przeszły. Sprawdzono osadzony Core i domyślną konfigurację. |
| Chmura, kompilacja krzyżowa Windows x64 | `cargo build --locked --release --target x86_64-pc-windows-gnullvm` | Powstał EXE x64. Potwierdzono obecność całego JAR-a Core w pliku. Kompilator Rust zakończył build lokalny i krzyżowy bez ostrzeżeń. |
| GitHub Actions, Windows x64 | Wcześniejszy przebieg PR dla kodu `6ef0fa3` | Wszystkie 8 zadań przeszło. CI zbudował EXE, 6 wariantów Core, paczkę przenośną, instalator i niepodpisany MSIX z tożsamością testową. Sprawdził instalację, autotest zainstalowanego launchera i odinstalowanie. [Przebieg CI](https://github.com/MrVengance/venbu-launcher/actions/runs/46608153788) |

Najnowszy zakończony przebieg zbiorczy dla commita `4a002fc`: 8/8 zadań, 60/60 testów Rust, oba samodzielne testy Java, sześć wariantów Fabric Core, EXE, instalator, portable i niepodpisany MSIX. [CI](https://github.com/MrVengance/venbu-launcher/actions/runs/46623727940). Powyższe historyczne wyniki chmury nie dotyczą najnowszego kodu.

## Usunięte błędy i rozbieżności

- Parser zachowuje puste wartości, także na końcu listy. Argumenty `--name "" --demo` trafiają do gry jako trzy elementy. Test obejmuje również ścieżkę Windows ze spacją oraz kilka pustych wartości. [Parser i regresja](Venbu-Rust-0.13/Venbu-Rust-0.13/src/engine.rs)
- Nowe ustawienia zastępują bieżący plik atomowo po zapisaniu danych i przygotowaniu kopii. Tylko poprzedni plik, który daje się odczytać jako konfiguracja launchera, może zastąpić dobrą kopię zapasową. Niepoprawny plik jest zachowywany osobno. Testy sprawdzają zapis po odzyskaniu ustawień oraz zachowanie bieżącej konfiguracji i możliwość ponowienia zapisu po błędzie kopii. [Zapis i testy](Venbu-Rust-0.13/Venbu-Rust-0.13/src/settings.rs)
- Błąd zapisu pozostaje widoczny do udanej próby. Launcher pozwala ponowić zapis przed restartem do nowej wersji lub automatycznym zamknięciem po starcie gry. Przyciski otwierające foldery pokazują wynik operacji.
- Usunięto nieużywany import `BTreeMap` i funkcję `stat`. Dokumentacja wskazuje instalator 1.0.5 oraz opisuje dodawanie paczki FPS do istniejącego katalogu modów. [README](README.md) · [Instrukcja użytkownika](docs/USER-GUIDE.md)

## Runda 2 — zarządzanie importami (zweryfikowane w CI 46623727940)

- Trwałe nazwy wyświetlane, sortowanie, wybór, otwieranie folderów i usuwanie wpisów z listy z potwierdzeniem. Dane gry pozostają na dysku; nie ma operacji fizycznego kasowania importu.
- Lista pamięta poprzednie foldery, ukrywa usunięte wpisy także po restarcie i oznacza brakujące foldery. Ręczny wybór przywraca ukryty wpis. Bufor listy odświeża się co 2 sekundy.
- Dodano dwa testy regresji konfiguracji i zachowania plików. Nie uruchomiono ich lokalnie; wynik dla tej zmiany zostanie ustalony przez GitHub Actions.

## Runda 3 — wydajność biblioteki modów (zweryfikowane w CI 46623727940)

- Pasywne odświeżanie wykorzystuje poprawnie odczytane metadane JAR o niezmienionej ścieżce, rozmiarze i czasie modyfikacji. Ręczne odświeżanie oraz operacje modyfikujące pliki nadal wymuszają świeży odczyt. Nie jest to weryfikacja kryptograficzna zawartości.
- Zmiana instancji unieważnia stary skan, błędy i zestawy modów. Puste wyszukiwanie omija przetwarzanie tekstu. Poprawiono też zapamiętywanie zastąpionego folderu importu.
- Dodano test regresji odświeżania po zmianie i usunięciu JAR. Testy tej zmiany nie zostały uruchomione lokalnie.

## Kolejna optymalizacja — GUI, start, pamięć i Core (zweryfikowane w CI 46623727940)

- Wirtualizowana lista modów ogranicza liczbę renderowanych elementów, a statystyki ON/OFF są liczone jednym przebiegiem.
- Scalanie bibliotek korzysta z indeksu zamiast przeszukiwania listy; indeks zasobów jest walidowany przed pobieraniem, a po błędzie pracownicy kończą przydzielanie kolejnych pobrań. Weryfikacja SHA-1 pozostaje bez zmian.
- Na Linuksie odczytywana jest rzeczywista dostępna pamięć z /proc/meminfo; Windows zachowuje dotychczasowe API i reguły doboru RAM.
- Core ogranicza pracę poza aktywną rozgrywką i przy zerowym poziomie adaptacji; pomiar GC jest resetowany przy zmianie aktywności, a pomiary pamięci są spójniejsze. Nie zmieniono poziomów jakości ani zachowania HUD.
- Dodano dwa testy regresji. Zmiany oczekują na kompilację i testy CI; wzrost wydajności nie został zmierzony.

## Kolejna optymalizacja — I/O, aktualizacje i responsywność (zweryfikowane w CI 46623727940)

- Lista zestawów modów jest wyprowadzana z tego samego skanu biblioteki, bez dodatkowego rekurencyjnego skanowania dysku. Wykrywanie loadera korzysta z iteratorów bez klonowania metadanych JAR. Diagnostyka logu działa poza wątkiem GUI.
- Identyczny zapis ustawień nie nadpisuje dobrej kopii zapasowej ani nie wykonuje zbędnego synchronizowania pliku.
- Weryfikacja aktualizacji nadal obejmuje SHA-256 dokładnie tych bajtów, które zostaną rozpakowane. Duże archiwa korzystają z prywatnego pliku tymczasowego zamiast bufora w RAM; odrzucono dowiązania przy ponownym użyciu pakietu.
- Dodano testy regresji niezmienionych ustawień i integralności kopii aktualizacji oraz porównanie zestawów z obu mechanizmów odczytu. CI nie zakończyło się jeszcze dla tej zmiany.

## Kolejna optymalizacja — ponowny start i kompatybilność argumentów (zweryfikowane w CI 46623727940)

- Rozpakowywanie porównuje istniejące biblioteki natywne bajt po bajcie z archiwum i nie przepisuje identycznych plików. Zmodyfikowane pliki są nadal naprawiane. Nie pomijamy weryfikacji SHA-1 pobieranych archiwów.
- Zapis profilu grafiki pomija identyczną zawartość, sprawdza typ pliku i odrzuca dowiązania; launcher nie zapisuje ponownie poprawnej sumy kontrolnej biblioteki.
- Argumenty JVM i gry są rozwijane jednokrotnie, bez zastępowania fragmentów już wstawionej wartości. Scalanie bibliotek uwzględnia rozszerzenie artefaktu Maven. Identyfikator profilu Forge/NeoForge podlega istniejącej walidacji komponentów ścieżki.
- Wygasła sesja jest wykrywana przed rozpoczęciem pobierania. Dodano trzy testy regresji; wynik kompilacji i testów tej zmiany jest jeszcze nieznany. Nie zmierzono przyrostu FPS ani skrócenia startu.

## Kolejna optymalizacja — biblioteka, import i frametime (CI oczekuje)

- Widok biblioteki buforuje indeksy wyników filtrowania, liczniki ON/OFF oraz wykryty loader dla konkretnego niezmiennego skanu i zapytania. Nie przetwarza całej listy w każdej klatce GUI.
- Na Windows przełączanie stanu JAR korzysta z przeniesienia w obrębie tego samego katalogu bez nadpisywania celu. Nie kopiuje całej zawartości. Pozostałe platformy zachowują mechanizm kopiowania z kontrolą rozmiaru.
- Import zapisuje dane w katalogu staging, a dopiero po ukończeniu publikuje instancję. Niekompletne kopie po przerwaniu nie są automatycznie wykrywane; limit kopiowania jest dopasowany do rozmiaru pliku.
- FrameController sortuje kończące się okno pomiarowe w miejscu. Usunięto drugi bufor 4096 wartości long (32 KiB) i kopiowanie okna bez zmiany definicji metryk.
- Dodano trzy testy Rust i rozszerzono FrameTest. Kompilacja najnowszej zmiany oczekuje na CI. Nie zmierzono przyrostu FPS, poprawy frametime ani czasów operacji na docelowym PC.

## Kolejna optymalizacja — aktualizator, GUI i paczka FPS (CI oczekuje)

- Samodzielna instalacja sprawdza aktualizacje przy każdym starcie, niezależnie od logowania i innych zadań. Górna belka pozostaje widoczna na wszystkich zakładkach po wykryciu nowszego zweryfikowanego wydania. Jedno kliknięcie przygotowuje pakiet i uruchamia nową wersję po ponownej weryfikacji. Automatyczne przygotowanie jest opcjonalne; Store pozostaje zarządzany przez Store.
- Uszkodzony plik pobranego pakietu można pobrać ponownie; stary plik zastępują dopiero bajty o prawidłowej sumie SHA-256. Nadal używana jest instalacja obok poprzedniej wersji. Stare skróty instalatora nie są automatycznie przekierowywane. Brak publicznego GitHub Release uniemożliwia rzeczywisty test aktualizacji end-to-end.
- Zachowano cache listy modów przy zmianie zakładki, zaplanowano odświeżanie bez ciągłego renderowania, wyczyszczono stare widoki po zmianie danych, uporządkowano mapy konfiguracji dla stabilnego zapisu. Bufor zależności Modrinth jest ograniczony do jednej transakcji; kontrola konfliktów wykorzystuje indeks identyfikatorów.
- Dodano dwa testy regresji. Zmiany oczekują na kompilację i weryfikację CI; nie zmierzono wydajności na docelowym PC.

## Pozostałe zadania

1. Na rzeczywistych instalacjach Windows 10 i 11 sprawdzić logowanie, wejście do świata, import zestawów, aktualizację i odzyskiwanie danych. Zweryfikować zgodność z grą dla deklarowanych loaderów i wersji Core.
2. Zmierzyć czasy klatek w kontrolowanych warunkach, zanim zostanie podany wpływ Core na wydajność. [Procedura benchmarku](Venbu-Rust-0.13/Venbu-Rust-0.13/BENCHMARK.md)
3. Przed publikacją przejść przegląd licencji i prywatności, podpisywanie instalatora oraz walidację MSIX z docelową tożsamością wydawcy. [Lista kontrolna wydania](docs/RELEASE-CHECKLIST.md) · [Wymagania Store](docs/STORE-SUBMISSION.md)

## Utrzymanie raportu

Kolejne zadania prowadzimy na `develop/1.0-polish`. Po każdym zakończonym zadaniu aktualizujemy ten plik w ramach tej samej zmiany. Zapisujemy datę, wynik i zakres wykonanej weryfikacji oraz przenosimy rozwiązane problemy z listy otwartych.

## 1.0.6 / Core 0.3.1 — candidate
- Bounded three-way selection for p95; only the slow tail is sorted for detailed metrics. Added deterministic tests for identical, random and ring-overflow frame durations.
- Manual option changes remain authoritative until the relevant adaptive level recovers; rejected option writes are not retried until recovery. Experimental F3 cache hits do not extend expiry. GC monitoring is allocated only when metrics are enabled.
- The 1.21.4 installed managed filename intentionally remains venbu-core-0.3.0.jar to preserve ownership receipts; its embedded mod metadata and build artifact are 0.3.1. The other targets retain their version-specific managed names.
- CI and real game measurements still need verification for this candidate; no measured FPS gain claimed.

## 1.2.0 / Core 0.8.0 — combined candidate
- Adaptive feedback trials with rollback and cooldown; conservative Sodium/Embeddium chunk-mode handling.
- Fresh per-window metrics, reusable GC counters, and previous-session FPS/p95 plots in Performance Center.
- Test coverage for guard transitions and frame-window metadata. Full renderer culling, chunk scheduler replacement, input pipeline changes and reliable CPU/GPU bottleneck detection are deferred until actual runtime profiling. No FPS improvement has been measured. Historical 1.0.6 notes above are retained.

## 1.9.0 / Core 0.9.0 — combined candidate
- Independent module trial, acceptance and rejection state, conservative alternative-renderer exclusions, per-module launch settings and safe mode.
- Bounded asynchronous metric output; stutter/max-frame telemetry, optional render wall-time profiling, weak world reference in experimental F3 cache.
- Lazy asset download URL construction, deduplication before sorting and skipping legacy asset mapping loop on modern versions. Full SHA1 verification is retained.
- Performance Center and CSV extended; old settings and numeric logs remain readable. CI tests new module behavior and stutter counters. No automatic changes to third-party mod files.
- Deferred: replacement chunk rebuild scheduler, new rendering/culling algorithms, changes to client task/input pipeline, cross-session learned hardware profiles and automatic crash rollback. These require deeper runtime integration; existing module safe mode is manual. No claim of measured speedup.

## 1.9.1 / Core 0.9.1 — candidate
- Experimental, disabled-by-default singleplayer chunk upload budget; optional mixin, no Sodium/Embeddium overlap. FIFO progress and periodic full drains.
- Per-module learned priority on matching launch context, revalidated every session. One early-exit automatic safe retry preserving the original failure log.
- Standalone tests for budget progress, preferred-module feedback and context parsing. Full chunk rebuild scheduler replacement, new culling renderer and game task/input pipeline changes remain deferred. No persistent GPU-specific hardware tuning or recovery of later crashes.

## 1.9.2 — GUI, full instance migration, adaptive frametime
- Responsive mod card pagination; restyled shell and compact controls.
- Broader data migration (128 GiB / 500,000 files / 64 levels), explicit exclusions, report, preserved FOV and graphics settings, nested version groups and visible archives.
- Core 0.9.2: sustained spike pressure, two measured trial windows, stutter-aware acceptance, weak world reference, chunk upload budget only under pressure. Optional FPS pack candidates: BadOptimizations and MoreCulling through existing resolver. No arbitrary replacement of existing mods or version metadata execution.

## 1.9.3 — isolated mod version navigation
- Version folders replace the entire content on entry; back arrow, no main-page scroll, persistent top navigation.
- Metadata-aware version grouping with conservative fallback to unknown; current-version-only toggles and bulk enable. No automatic runtime mod migration on browsing.

## CI optimization (1.9.3)
- Official GitHub Actions cache for Cargo downloads and dependency build artifacts, keyed by runner image, Rust compiler, architecture and resolved lockfile. Workspace executable is uploaded before cleaning workspace outputs and saving cache. Gradle cache retained.
- Replaced redundant cargo check with cargo test --locked --all-targets; release build and all smoke tests retained. Cache scope follows GitHub branch rules; first run is cold, repeat runs on the same branch can reuse it. No promised speedup before timing results.

## 2.0.0 candidate / Core 1.0.0
- Allocation-free quantile selection for 1% and 0.1% low; invalid trial data rejected; pressure changes cancel mixed comparisons.
- Opt-in bounded chunk upload admission with incremental backlog headroom; original queue order preserved.
- Buffered asset verification, expected-size validation, early mod preflight, inexpensive log rotation, cached version groups, duration-weighted session FPS.
- Existing full CI retained, including all six Core targets and installer/uninstaller checks; new branch has cold dependency build cache. Real gameplay and GUI verification, OAuth approval, signing and owner release authorization remain release gates. No new replacement renderer, game task scheduler or GPU bottleneck identification is claimed.

## 2.0.1 candidate
- Device authorization opens a validated Microsoft HTTPS address in the system browser; separate sign-in panel, code copy, reopen and cancel. No credential persistence, no entitlement bypass. Device-code entry remains necessary; PKCE/loopback not enabled without a registered redirect.
- Eight persistent UI languages, English default. Main labels translated; technical diagnostics and some dynamic status strings remain original. Improved type scale, spacing and contrast. Native GUI and live OAuth verification remain release gates.

## 2.1.0 candidate
- Modrinth search, staged install and required dependency resolution; individual compatible updates retain the previous JAR. Local audit warns about possibly missing top-level dependencies. Unknown or embedded dependencies can produce advisory findings.
- Optional Windows-user DPAPI session storage; up to eight accounts, expiry and online profile verification, no refresh tokens. Instance isolation is optional. First-run guide, known-launcher discovery, zoom, animated navigation, asset-count progress and eight-language main controls.
- Crash classification, portable game settings export to user-selected folder, verified updater self-test before switching, existing official-file repair. CPU thread-time telemetry and settings-aware learning context. This is not a GPU utilization measurement.
- Real cloud service integration, Discord application registration/RPC, downloaded project icons, GPU timers, new rendering/task scheduler, and adaptive GC switching are not implemented. Existing Smart Chunks remains opt-in; actual gameplay, DPAPI, updater handover and GUI require native tests. No public release authorized by CI.

## 2.1.1 candidate
- Bounded PNG thumbnails from Modrinth CDN only, downloaded off the GUI thread with redirects disabled; fallback icon for unsupported images.
- Portable settings restore validates all inputs before publishing and retains previous settings, with rollback attempt on errors. No cloud provider or account data transferred.

## 2.4.0 / Core 1.2.0 candidate
- Bounded retry for interrupted official downloads and update archive validation; atomic same-volume replacement on Windows, no retry for permission failures; config guardian bounds backup and rejects symlinks/reparse points.
- Preflight checks runtime/instance separation, writability, available disk and RAM; session expiry rechecked before spawning game. Windows process/window monitoring is advisory and only runs while launcher stays open, never kills games. Cleanup only launcher-owned partial transfer filenames older than seven days under runtime. Fixed-category support export contains no raw logs.
- Opt-in Smart GC uses prior matching context, minimum 30 seconds/1000 frames, heap and CPU thresholds, GC cost and p95; safe start retry uses standard GC. Experimental opt-in GL timestamp sampling without blocking on unavailable results. CPU and GPU interval measurements are not proof of bottleneck. Added translations for new controls and regression tests.
- Still deferred: registered Discord RPC, full automatic update rollback after process start and durable installed shortcut handover, actual cloud provider integration, full translation of dynamic diagnostics and native GUI/real OAuth/updater tests. No claim of exhaustive defect elimination or public release.

## 2.4.1 candidate
- Optional Discord IPC, local desktop client only, user-supplied application ID or build-time VENBU_DISCORD_CLIENT_ID. No account or server details shared. Off by default; presence ends when launcher exits. Official Venbu application registration remains required for branded presence.
- Update supervisor reverifies staged package, waits for current UI to exit and starts candidate with a private temporary readiness marker. Candidate must acknowledge within 35 seconds; otherwise previous launcher is restarted. Only the candidate launcher process can be terminated. No permanent shortcut redirect or rollback after successful initial handover. Requires both versions to support handover for end-to-end testing.
- Expanded translations for operation statuses and new controls; raw technical errors remain untranslated.

## 2.4.2 — handover stability candidate
- Supervisor waits up to 30 seconds for the previous UI to release the shared-state mutex, without a blocking duplicate-instance dialog. Ordinary launches retain the four-second timeout.
- Rollback handles a child exiting naturally between the final process check and termination attempt.
- Disabled Discord IPC blocks on configuration changes instead of waking every ten seconds.
- Development candidate only; public release remains on hold pending hands-on Windows tests and benchmark evidence.

## 2.5.0 — mandatory Venbu Core 1.3.0 candidate
- Core is mandatory for the six packaged Fabric targets; old per-module settings are normalized and ignored at launch. Missing version-specific Core is an actionable error, not a silent fallback.
- Read-only Core status replaces module switches. Mod-library toggle protects Core by mod ID. Automatic safe retry is retained internally; experimental GPU profiling, HUD cache and chunk-upload interception remain off pending validation. Visual adaptation follows the FPS profile; all supported profiles retain local metrics and automatic GC selection.
- Only receipt-owned incompatible Core copies are archived when changing versions or modloaders. Independent copies are left untouched with an actionable diagnostic. Core hashes are excluded from Modrinth lookup/update. Idle render callbacks bypass sampling after transition cleanup where GPU profiling is disabled; redundant equal-rank frame selection is skipped. Development only, no release authorization.

### 2.5.0 — feature activation follow-up
Project owner reports successful hands-on tests of GPU timing, debug HUD caching and chunk upload budgeting on 2 December 2026. Enabled the three automatically in compatible configurations: GPU timing with local metrics and OpenGL capability checks; HUD caching and chunk budgeting in the maximum-FPS profile, limited to singleplayer, with chunk budgeting excluded under Sodium/Embeddium. Safe retry disables all three. New policy regression checks added. This report is not independent validation across every supported game/driver combination; public release remains on hold.

## 2.5.1 — mandatory FPS Pack candidate
- Expanded stable optimization candidates to 15 projects, with renderer exclusivity and per-version/loader resolution. Managed pack files and Core are excluded from the normal mod list and toggles. Existing personal mods are preserved; conflicting candidates are skipped and reported. Pack verification runs before launching modded Minecraft; explicit Vanilla retains its semantics. Local one-day cache is invalidated by game/loader/version and mod file metadata changes. Downloads retain hash verification; dependency files installed for the pack receive a reserved prefix. Core 1.3.0 source and runtime policy unchanged. No public release authorized.

- Follow-up: FPS Pack is indicated outside the MODY tab; managed JAR content hashes participate in cache invalidation. Existing identified pack projects are reconciled for required direct dependencies, rather than blindly re-downloaded. Regression coverage added for cache invalidation.

## 2.6.0 — Core 1.4.0 adaptive coordinator candidate
- Conservative bottleneck estimates use smoothed frame windows, CPU thread timing, sampled GPU intervals, GC and heap pressure; two matching windows required. Unknown evidence remains unknown. Module trials are prioritized, still reversible and benchmark-gated. Existing renderer exclusions retained.
- Chunk pacing resets on world/focus/measurement changes and uses smoothed p95. GPU timer samples by elapsed time, not FPS, and only reads completed queries. Local diagnostics and CSV expose bottleneck estimates. Java and Rust regression tests added; Windows and actual gameplay validation pending.
- Direct OS scheduling, dedicated VRAM monitoring, texture cache, deeper allocation/particle/occlusion hooks and startup acceleration not implemented in this candidate; require mapping-specific implementation and profiling. Broader launcher changes reserved for later. No public release authorized.

## 2.6.1 — Core 1.5.0 candidate
- WorkBudget applies a bounded CPU-pressure adjustment to the existing FIFO chunk-upload budget (singleplayer, no alternative renderer). No OS affinity, priorities or task reordering.
- VRAM sampling uses NVX counters only on supported drivers, with unknown sentinels elsewhere; reports are local. Dedicated cross-vendor VRAM management is not implemented.
- Smart Startup defers memory/CPU/VRAM metrics, GPU timer and the frame sample buffer until active gameplay; the buffer is reused. Chunk budget resets reuse existing thread-local state.
- Single-entry sprite atlas lookup and deterministic particle animation lookup caches are invalidated during resource updates and are restricted to the render thread. Disabled under identified overlapping mods; never cache random selection or allocate GL textures. Unit tests cover lookup semantics and budget bounds; game integration and performance need native tests. Existing renderer culling is not replaced; an independent Smart Occlusion algorithm remains pending because overlapping rendering hooks need profiling and version-specific validation.
- Added CI and self-test class verification for the new components and bumped launcher/Core versions. Development candidate only; no public release. The broader launcher roadmap remains deferred.

## 2.6.2 — Core 1.5.1, Smart Occlusion Manager
- CI #154 for 2.6.1 succeeded (six mapping builds, launcher tests, EXE and package). Branch 2.6.2 based on that exact commit.
- Immutable renderer/provider detection centralizes chunk, atlas and particle hook exclusions. If dedicated entity culling is present, Core preserves entity-distance settings instead of trialling a lower distance. Surface-culling detection is diagnostic, not control of third-party internals. No extra occlusion pass or GPU visibility query is added. Existing culling mods remain responsible for their own algorithms.
- Added owner flags to local performance reports and CSV, backward-compatible optional parsing; regression tests for provider combinations and class verification in CI.
- First Core roadmap has conservative implementations; actual FPS and game-runtime compatibility must be measured on target systems. No public release authorized. Broader launcher roadmap unchanged.

## 2.7.0 — launcher roadmap, first candidate
- Based on full CI #168 success. Parallel stable FPS candidate metadata queries (four at a time), still deterministic resolution. At most four safe updates to launcher-prefixed, hash-identified pack files per verification cycle, with reverse pinned dependency checks, old JAR backups, no updates to imported filenames. Failed compatible updates are deferred only if the original hash remains unchanged.
- Short-lived bounded version-manifest cache; checksum checks for game libraries/assets retained. Estimated missing asset bytes checked against free disk plus reserve. Launch preparation duration reported to the user.
- RAM plan reserves proportional OS headroom; adaptive prior preference requires multiple recent accepted observations and newest evidence. ZGC retention requires measured data. Benchmark percentage comparison gated by matching session context, not a controlled benchmark.
- Native runtime profiling, resumable/shared transfers, broader universal Core support, UI redesign and additional background/Guardian/pack improvements remain pending. No public release authorized.

## 2.7.1 — remaining launcher roadmap
- Download Engine: bounded same-operation HTTP Range retry, exact Content-Range and size checks, full SHA-1 verification before atomic publication; fallback to full download if server ignores range; partials do not survive a terminated launcher. Added local HTTP regression test.
- Universal Core: embedded Java 8-compatible read-only JVM agent (heap and GC samples every 20 seconds) on other Java 8+ versions/loaders; mapped Fabric Core remains unchanged on the six supported versions. No class transformations, network activity or FPS estimates in universal mode. One startup retry without launcher agent on early exit. Added bytecode/manifest verification and Java 21 smoke test. Not a claim of mapped rendering support on every game version.
- Smart Background: fivefold longer work polling interval while window unfocused, suspend periodic mod-folder scans while unfocused (initial/missing views still load); RPC already sleeps when disabled. No OS priority or process changes.
- UI 2.0: home header shows game version, loader and actual capability tier, status bar includes all active operations, adjusted animation time. No wholesale replacement of existing layout. Rendering and game runtime still require manual testing.
- All roadmap items have an initial implementation; public release remains on hold. No measured FPS gains claimed.

## 2.7.2 — user testing fixes
- Removed the all-version folder picker and back navigation in MODY. Current-only scope is always derived from selected Minecraft version; other files remain untouched. Regression tests cover shared imported directories, version switching, broad metadata, disabled mods, conflicting folder metadata and cached group invalidation.
- Removed Discord Rich Presence completely at the owner's request: no UI, saved configuration fields, IPC worker or developer portal instructions. Legacy settings remain readable.
- Added stable updater regression case for 2.7.1 to 2.7.2; production endpoint still requires a public stable release with the verified Windows ZIP asset. No public release authorized or published in this change. Live upgrade and Windows UI remain to be tested.

- Fixed premature successful launch detection: Java game subprocess uses CREATE_NO_WINDOW and redirected logs, launch completion requires a visible responsive GLFW/LWJGL window owned by the game PID for three consecutive observations. A 120-second window timeout keeps the launcher open and preserves the still-running child; no automatic forced termination. Actual game hang cause requires local game logs and Windows smoke test.

## 2.7.3 candidate
- MODY now scans only live mods, excludes archived import and activation backups, and deduplicates visible identities with direct enabled copies preferred. Original files untouched. Regression fixture includes 421 archived files and duplicate live copies.
- Optional diagnostic safe start disables Core hooks, JVM agent and ZGC; preserves imported mods and settings. Added shortcut to local logs. The reported failure to open Minecraft within 120 seconds is not yet root-caused; obtain the local game log and test on Windows before claiming resolution or publishing this candidate.

- User's 1.21.4 log shows a render-thread NPE in CrashReportSection.shouldGenerateStackTrace, masking the original exception, and a VanillaFix/NotEnoughCrashes redirect collision. Core 1.5.2 adds a null-safe String.equals redirect for the crash report method (optional injection, enabled also in safe mode). Diagnostic classifications added. Original startup fault remains unverified; no automatic removal of user mods. No publication until requested after validation.

### 2.7.3 durability and startup follow-up
- Root cause of restart rollback: 2.7.2 only launched a side-by-side candidate, leaving installed EXE and existing shortcuts at 2.7.1. New child locates the actual legacy supervisor entry point (or validated per-user installation/previous receipt), stages version-specific Core jars, atomically replaces the installed EXE, verifies checksum and runs installed self-test, and restores the old EXE if validation fails. Existing shortcuts are not rewritten. Errors are visible; uncertain portable installations require installer repair. CI exercises the same commit function and reopens the replaced executable twice; it does not simulate a real user's GUI or OAuth session.
- Account persistence remains explicit opt-in via Windows DPAPI (no password or refresh token storage); it is now visible on the main screen. Valid remembered sessions and selected account order are saved before updates, vault errors are shown, preferences save when changed, and test fixtures verify encrypted sessions survive the durable update. Expired or never-saved sessions cannot be restored.
- Startup: detect confirmed uncaught main/render thread exceptions before waiting for a window; stop only the just-spawned failed child, preserve logs, and retain one recovery attempt. Record PID plus process creation time to prevent duplicate launches even after closing the launcher. No arbitrary processes terminated. Actual original crash masked by the crash-report NPE remains to be verified on the user's PC.
- MODY excludes backup sets, deduplicates non-runtime copies, and leaves duplicate enabled runtime JARs individually visible for repair. No user mods deleted.
- No public 2.7.3 release authorized in this candidate workflow. Full Windows CI, actual update/reopen from 2.7.1 or 2.7.2, and Minecraft runtime validation required before marking fixes verified.

## 2.7.4 candidate
- Fixed top navigation PLAY next to nickname, shared launch action; compact grouped Settings and Tools, pagination instead of explicit scroll areas; viewport-based zoom fitting. Existing functions preserved. Visual layout still requires real GUI verification.
- Standard resourcepacks and options.txt were already copied; selected nested mod folder imports now also merge valid packs from corresponding resourcepacks/<version> and versions/<version>/resourcepacks into the game's root resourcepacks. Added manual non-overwriting recovery into current instance, preserving settings and existing packs. Actual user's original launcher folder layout and import report have not been inspected; these are possible causes, not a confirmed diagnosis. New regression fixtures cover nested pack paths and existing settings. No public release authorized.

## 2.7.5 candidate
- Default-on `reopen_after_game` setting (including existing configurations). With close-on-launch enabled, minimize the same Venbu process after a confirmed responsive game window and restore it after the exact monitored game child exits (normal or crash). With reopen disabled, retain original actual launcher exit; with close disabled, keep launcher visible. Explicit manual closure ends automatic restoration. No account token persistence changes, no second launcher, and no new game launches or updates while the monitored game is active. Windows-native restoration wakes a minimized window; automatic tests cover configuration defaults, mode selection and monitored child exit. Actual minimized GUI behavior still needs Windows user verification.
