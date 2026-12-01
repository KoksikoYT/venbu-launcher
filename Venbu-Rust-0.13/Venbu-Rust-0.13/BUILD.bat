@echo off
cd /d "%~dp0"
where cargo >nul 2>nul || (echo Install Rust and C++ Build Tools & exit /b 1)
where gradle >nul 2>nul || (echo Install Gradle 8.12 and JDK 21 & exit /b 1)
call gradle -p core clean build
if errorlevel 1 exit /b 1
if not exist core\build\libs\venbu-core-0.9.1.jar (echo Core JAR missing & exit /b 1)
cargo build --release
if errorlevel 1 exit /b 1
echo EXE: target\release\venbu-launcher.exe
