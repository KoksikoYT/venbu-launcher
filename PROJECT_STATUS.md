# Venbu Launcher 2.1.0 — stan projektu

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

## CI optimization (develop/next; launcher stays 1.9.1)
- 1.9.1 base run 46639971397: all eight jobs successful in 5m53s.
- Added pinned Rust dependency/build cache, enabled Gradle cache writes on the persistent development branch, removed duplicate cargo check, and added manually selectable quick mode. All release validation retained in full mode. Cache benefits need a second run on the same branch.

## 2.0.0 / Core 1.0.0 — development candidate
- Adaptive measured FIFO upload budget and pressure telemetry, sampled render-thread CPU/wall timing, invalidation of confounded module trials.
- Parallel checksummed library preparation (up to six workers), serial native extraction/classpath order retained, existing hashes still verified. Extended benchmark exports, heap trend warning and early-retry diagnostics.
- CI remains on develop/next; full builds queue instead of canceling active builds. New culling renderer, distance-based chunk rebuild scheduler, gameplay task scheduling, reliable GPU utilization and persisted crash-safe configurations remain deferred. No release published.

## 2.1.0 UI candidate
- Compact Start, top navigation, separate full-window mod library, no page scroll, paginated imported folders, settings and tools subpages.
- Core stays 1.0.0. Existing launch/auth/repair/backup/update operations retained. Headless UI layout regression test at 1000x700. CI and real Windows visual verification pending.

- UI fix: first CI caught 26-point overflow on Performance settings. RAM/graphics, instance controls, charts and update/license panels now share horizontal columns. Minimum-window regression remains unchanged and reports all overflowing pages. No reintroduction of page scrolling.

## 2.1.1 authentication diagnostics
Mojang Enforcement confirmed allowlist approval; Minecraft Services still returns HTTP 403. Added bounded JSON error classification, validated UUID correlation headers and public app ID to the existing status detail. Raw bodies, access tokens and account identifiers are not logged. No change to account authorization or service restrictions. Cause still requires a real login attempt.

## 2.1.2 persistent sessions and dependency preflight
- Windows current-user DPAPI encrypts Microsoft refresh credentials, client-ID bound; requests offline_access on next interactive login, refreshes before expiry and at startup, retries temporary failures, explicit logout clears local credential. Microsoft can still revoke refresh tokens and demand login.
- Fabric preflight locally detects absent known common libraries (including nested jar metadata); one-click repair or opt-in automatic install via existing Modrinth SHA-1/metadata/duplicate checks. No forced activation of disabled mods, no version replacement. Fabric remains final version solver. Unknown dependencies and version-range incompatibilities are not automatically solved. Live OAuth and actual modpack test still needed.

## CI optimization (2.1.2, workflow only)
Baseline 2.1.2 full CI: 5m50s, Rust tests 34s, Rust release 1m51s; fallback Rust dependency cache restored, exact key miss. Default Core 1.21.4 built once; other five mapped versions remain parallel. Trusted main/develop/next runs can reuse exact source-tree/workflow/verifier/OS/arch/mapping-keyed Core JARs, verified SHA-256 and metadata/classes at every use. Pull requests and manual rebuild_core runs compile Core from source. Java tests, full Rust LTO, release executable smoke tests, installer/MSIX and provenance remain. Stable Rust toolchain installation skipped if already installed. No claim of measured speedup until warm-cache run completes.

## 2.1.3 crash and interface hotfix
User-provided game log identified IllegalClassLoadError for ModulePolicy in the reserved Mixin package. Split four Mixin classes into pl.venbu.core.mixin; helpers and plugin remain outside it. Core bumped to 1.0.1 with automatic managed-JAR replacement, verified package namespace in CI and embedded-JAR test. Windows launch now suppresses empty Java console and observes visible process windows for at least 20 seconds, allowing one safe-mode retry on early nonzero exit; after 120 seconds without a confirmed window keep Venbu open with a diagnostic. Restyled existing GUI without introducing new navigation or global scrolling. Runtime game-start and visual appearance still require a real desktop test.

## 2.1.4 import and version-scoped libraries
- Import preserves the complete nested mods tree instead of relocating version sets to root. Fabric uses the standard root plus an explicit @file list of selected nested JARs; other loaders retain root-only launch behavior. Matching version groups, selection for ambiguous alternatives, duplicate detection, disabled states, and selected-scope dependency/FPS installation use the same resolver.
- Supplement existing import from original game directory, including resourcepacks aliases, version-specific assets, missing configuration, and options key bindings/resource pack selections with backup. Existing mod/config/pack files are not overwritten. New conflicting copies can be disabled. Existing worlds are not merged during repair. Credential-like files and symlinks are excluded. The original source is unchanged.
- UI lists nested mods and allows toggling in place. Effective scope calculation runs in the scan worker; startup reuses resolved rows for Core learning context. Added regression tests. Real launcher-specific Perspective implementations and runtime behavior still require user test.

## 2.1.5 dependency and startup recovery
Detect supported Fabric library version predicates and nested Java dependencies before launch; Java uses Mojang's default unless explicit mod requirements require a compatible newer LTS (21/25). Known library upgrade checks downloaded JAR metadata and checksums, preserves the original files outside mods, and attempts rollback on failure. Launch failures open a repair action for the exact attempted Fabric instance. On Windows only a visible GLFW window can signal startup; AWT error dialogs do not qualify. Launcher optionally minimizes, never automatically closes on game start, monitors the process until exit and restores itself. Unknown dependency predicates and actual runtime compatibility still require Fabric validation.
