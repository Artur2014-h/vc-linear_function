@echo off
cd /d "%~dp0"

set "CARGO=%USERPROFILE%\.cargo\bin\cargo.exe"
if not exist "%CARGO%" set "CARGO=cargo"

set "VSWHERE=%ProgramFiles(x86)%\Microsoft Visual Studio\Installer\vswhere.exe"
if not exist "%VSWHERE%" goto :no_vs

for /f "usebackq tokens=*" %%i in (`"%VSWHERE%" -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath`) do set "VSINSTALL=%%i"

if not defined VSINSTALL goto :no_vs

call "%VSINSTALL%\VC\Auxiliary\Build\vcvars64.bat"
if errorlevel 1 goto :no_vs

echo.
echo Сборка и запуск Rust-версии...
echo.
"%CARGO%" run --release
goto :done

:no_vs
echo.
echo Не найден компилятор C++ Visual Studio.
echo Установите Build Tools for Visual Studio 2022 с workload
echo "Desktop development with C++", либо откройте
echo "x64 Native Tools Command Prompt for VS 2022" и выполните там:
echo   cargo run --release
echo.

:done
pause
