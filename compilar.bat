@echo off
rem Builds Open Editor and opens it. Double-click, or run "compilar.bat nolaunch" to only build.
setlocal
cd /d "%~dp0"

where cargo >nul 2>nul
if errorlevel 1 (
  echo Falta Rust. Instalalo desde https://rustup.rs y volve a ejecutar este archivo.
  pause
  exit /b 1
)

tasklist /fi "imagename eq openeditor.exe" 2>nul | find /i "openeditor.exe" >nul
if not errorlevel 1 (
  echo Open Editor esta abierto. Cerralo y volve a ejecutar este archivo.
  pause
  exit /b 1
)

echo Compilando Open Editor. La primera vez tarda bastante; despues es mas rapido.
cargo build --release -p filmcraft
if errorlevel 1 (
  echo.
  echo La compilacion fallo. Copia el primer mensaje que diga "error" y pasaselo al asistente.
  pause
  exit /b 1
)

echo Listo: target\release\openeditor.exe
if /i "%~1"=="nolaunch" exit /b 0
start "" "target\release\openeditor.exe"
