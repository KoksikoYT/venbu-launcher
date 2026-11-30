@echo off
cd /d "%~dp0"
gradle --no-daemon build
if errorlevel 1 exit /b 1
 echo JAR: build\libs
