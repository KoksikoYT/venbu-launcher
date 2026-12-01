# Stan projektu Venbu Launcher

**Aktualizacja: 2026-12-01** · **Sprawdzony commit aplikacji: `489948b`** · **Platforma docelowa: Windows x64**

Venbu Launcher 0.15.0 buduje się do pliku `venbu-launcher.exe`. Zawiera Venbu Core 0.3.0 dla Minecrafta 1.21.4 z Fabric. Wszystkie 11 testów jednostkowych przeszło. Pełny przebieg od logowania do wejścia do świata gry nadal wymaga sprawdzenia na Windows.

## Zaimplementowane funkcje

- **Instancje i uruchamianie gry.** Launcher pobiera katalog wersji, importuje folder gry do osobnej instancji, przygotowuje środowisko Java, biblioteki i zasoby. Weryfikuje sumy kontrolne pobieranych plików. Udostępnia Vanilla i Fabric oraz eksperymentalną obsługę Quilt, Forge i NeoForge.
- **Konto i mody.** Zaimplementowano logowanie Microsoft kodem urządzenia. Integracja z Modrinth dobiera wydania do wersji gry i loadera, sprawdza wymagane zależności oraz zadeklarowane konflikty i instaluje zestaw w pustym folderze modów.
- **Pamięć i grafika.** Launcher dobiera limit pamięci i opcje JVM. Core mierzy czasy klatek i obciążenie pamięci. W profilu Maximum FPS może dostosowywać cząsteczki, cienie, zasięg renderowania encji i tryb przebudowy chunków. Eksperymentalna pamięć podręczna prawej części ekranu F3 działa w trybie jednoosobowym.

## Środowisko i kompilacja

Źródła aplikacji znajdują się w [Venbu-Rust-0.13/Venbu-Rust-0.13](Venbu-Rust-0.13/Venbu-Rust-0.13/). Wersję launchera określa `Cargo.toml`, a wersję Core — `core/build.gradle`.

| Element | Sprawdzona konfiguracja |
| --- | --- |
| Maszyna chmurowa | Debian 13 x86-64, Rust i Cargo 1.100.1, Temurin JDK 21.0.13.1, Gradle 8.12 |
| Fabric Core | Loom 1.9.2 z deklaracji `1.9-SNAPSHOT`, Yarn `1.21.4+build.8`, Fabric Loader 0.16.10 |
| Przygotowanie kolejnej sesji | Skrypt instalacyjny zapisano w konfiguracji Cloud. Na przygotowanej maszynie jego kopia to `/workspace/venbu-toolchain/setup.sh`. Aktywacja powłoki: `source /workspace/venbu-toolchain/activate.sh`. Ponowne uruchomienie skryptu przeszło pomyślnie. |
| Dostęp do zależności | Publiczny internet jest dostępny. Maven Fabric zwrócił HTTP 200, a Gradle pobrał zależności Fabric i Minecrafta. |

Najpierw uruchom `gradle -p core clean build` w katalogu źródeł i poczekaj na zakończenie. Cargo osadza gotowy `core/build/libs/venbu-core-0.3.0.jar` w pliku wykonywalnym. Na Windows oba kroki wykonuje [BUILD.bat](Venbu-Rust-0.13/Venbu-Rust-0.13/BUILD.bat) przy zainstalowanych Rust MSVC i Visual Studio C++ Build Tools. W chmurze wersję release zbudowano kompilatorem LLVM-MinGW dla celu `x86_64-pc-windows-gnullvm`.

## Wyniki weryfikacji

| Sprawdzenie | Wynik dla `489948b` |
| --- | --- |
| Testy Rust | `cargo test --all-targets`: 9 zaliczonych, 0 błędów, 0 pominiętych. Obejmują m.in. argumenty starszych wersji, biblioteki Maven, konflikty modów i dobór pamięci. |
| Testy Javy | Oba samodzielne programy przeszły na JDK 21: `FrameTest` sprawdza pomiary klatek, a `PolicyTest` reguły adaptacyjne. Uruchamia się je osobno, poza zadaniem Gradle `test`. |
| Build w chmurze | Gradle zbudował Core. Przeszły `cargo check --all-targets`, kompilacja natywna na Linuksie i kompilacja EXE dla Windows x64. Potwierdzono obecność całego zbudowanego JAR-a w EXE. |
| Interfejs | Linux wyświetlił okno „Venbu Launcher” o rozmiarze 520 × 720 na wirtualnym ekranie. |
| Windows CI | Runner `windows-latest` wykonał testy i build release oraz opublikował artefakty `venbu-launcher-windows-x64` i `venbu-core-fabric-1.21.4`. [Workflow](.github/workflows/venbu-ci.yml) · [Przebieg dla tego commita](https://github.com/MrVengance/venbu-launcher/actions/runs/46455264789) |

## Znane błędy i ostrzeżenia

- Parser starszych argumentów gry w `src/engine.rs` pomija pusty argument w cudzysłowie. Dla `--name "" --demo` funkcja `legacy_args` zwróciła tylko `["--name", "--demo"]`. Istniejący test obejmuje tekst ze spacją w cudzysłowie.
- Kompilator Rust zgłasza nieużywany import `Path` w `src/main.rs`. Kompilacja kończy się powodzeniem.

## Pozostałe zadania

- Poprawić obsługę pustych argumentów w `legacy_args` i dodać test regresji.
- Zweryfikować na Windows logowanie z zarejestrowanym identyfikatorem klienta Microsoft, pobranie czystej instancji i wejście do świata Fabric 1.21.4 z wbudowanym Core.
- Sprawdzić starsze wersje gry i eksperymentalne loadery. Sprawdzić zestawy modów, w których dobranie zgodnych wersji wymaga cofnięcia wcześniejszego wyboru.
- Porównać czasy klatek przy tej samej scenie i ustawieniach oraz sprawdzić w grze zmiany przebudowy chunków i odświeżanie F3. Wpływ Core na FPS pozostaje niezmierzony.
