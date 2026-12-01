# Venbu CI — szybka kompilacja

## Tryby
- Push i pull request: pełne CI, jak wcześniej. Wszystkie 6 wersji Core, testy Java i Rust, release EXE, instalator, deinstalator, MSIX, manifest.
- Actions → Venbu Windows CI → Run workflow → develop/next → quick: testy Java i Rust oraz domyślny Core 1.21.4. Bez release EXE, macierzy pozostałych wersji i instalatora. Nie jest kandydatem do wydania.
- Run workflow → full: cały proces, również dla niezmienionego commitu.

## Cache
Rust cache (Swatinem/rust-cache v2.9.3 przypięty do SHA) przechowuje zależności i ich artefakty kompilacji, nie własny pakiet Venbu ani binaria z Cargo home. Klucz uwzględnia środowisko Rust, manifesty i lockfile. Gradle zapisuje cache na main i develop/next, z włączonym build cache. PR korzystają wyłącznie z odczytu. Szybki tryb odczytuje cache Rust, ale nie zapisuje go, aby nie zastąpić pełnej kompilacji cache zawierającym tylko testy.

Kontynuuj pracę na develop/next, aby ponownie wykorzystywać cache. Cache GitHub jest ograniczony zakresem gałęzi: sąsiednie gałęzie wersji nie korzystają z zapisów develop/next. Nie usuwaj istniejących gałęzi wydań. Pierwsze uruchomienie może być wolniejsze przez zapis cache; kolejne porównuj na tym samym commicie i w tym samym trybie. Nie zmieniono profilu release (LTO, codegen-units, strip). cargo test --locked --all-targets kompiluje i testuje cele, zastępując osobny cargo check; pełny release nadal budowany i sprawdzany oddzielnie. Nie pomijamy weryfikacji pakietu.

Until Cargo.lock is committed, CI generates it before cache restoration and runs tests/release with --locked. The resolved versions can change between runs; a committed lockfile is the next reproducibility improvement.
