@REM Purpose: Launches FunnyFileManager from Windows command prompts.
@echo off
setlocal
REM Build and run FunnyFileManager on Windows.
REM Compiler caching is opt-in, so this behaves exactly like plain Cargo.
cd /d "%~dp0"
set "FFM_CARGO_COMMAND=cargo"

if "%~1"=="" goto run
if /i "%~1"=="build" goto build
if /i "%~1"=="dev" goto dev
if /i "%~1"=="run" goto run
if /i "%~1"=="release" goto release
if /i "%~1"=="test" goto test
if /i "%~1"=="lint" goto lint
if /i "%~1"=="coverage" goto coverage
if /i "%~1"=="clean" goto clean
if /i "%~1"=="profile" goto profile
if /i "%~1"=="colorer" goto colorer
if /i "%~1"=="install" goto install
if /i "%~1"=="reinstall" goto install
if /i "%~1"=="help" goto help
if "%~1"=="-h" goto help
if "%~1"=="--help" goto help
if "%~1"=="/?" goto help

echo Unknown command: %~1
goto help_error

:check_cargo
where %FFM_CARGO_COMMAND% >nul 2>&1
if errorlevel 1 (
    echo Error: Rust/Cargo is not installed or not on PATH.
    echo Please install Rust from https://rustup.rs/
    exit /b 1
)
goto :eof

:build
call :check_cargo || exit /b 1
if /i "%~2"=="release" goto release_build
echo Building FunnyFileManager ^(debug^)...
%FFM_CARGO_COMMAND% build
if errorlevel 1 (
    echo Build failed!
    exit /b 1
)
echo Build successful!
goto end

:release_build
echo Building FunnyFileManager ^(release^)...
%FFM_CARGO_COMMAND% build --release
if errorlevel 1 (
    echo Release build failed!
    exit /b 1
)
echo Release build successful!
echo Executable: target\release\ffm.exe
goto end

:dev
call :check_cargo || exit /b 1
echo Building and running FunnyFileManager ^(dev^)...
%FFM_CARGO_COMMAND% run --bin ffm
if errorlevel 1 exit /b 1
goto end

:run
call :check_cargo || exit /b 1
REM Release by default: on Windows this launcher is how the file manager is
REM USED, not developed, and a dev-profile TUI redraws visibly slower. Cargo
REM has no default-profile setting (build.profile is not a config key), so
REM the launcher is the only place a Windows default can live.
echo Building and running FunnyFileManager ^(release^)...
%FFM_CARGO_COMMAND% run --release
if errorlevel 1 exit /b 1
goto end

:release
call :check_cargo || exit /b 1
call :release_build || exit /b 1
echo Running FunnyFileManager ^(release^)...
%FFM_CARGO_COMMAND% run --release
if errorlevel 1 exit /b 1
goto end

:test
call :check_cargo || exit /b 1
echo Running unit and integration tests...
%FFM_CARGO_COMMAND% test --features test-helpers
if errorlevel 1 exit /b 1
echo Running keepass feature tests...
%FFM_CARGO_COMMAND% test --features test-helpers,keepass --lib keepass
if errorlevel 1 exit /b 1
echo Running BDD tests...
%FFM_CARGO_COMMAND% test --features test-helpers,s3 --test bdd --test bdd_ru
if errorlevel 1 exit /b 1
goto end

:lint
call :check_cargo || exit /b 1
where python >nul 2>&1
if not errorlevel 1 (
    python "%~dp0ffm.py" lint %2
    exit /b %ERRORLEVEL%
)
echo Running fmt and clippy lints...
%FFM_CARGO_COMMAND% fmt --all -- --check
if errorlevel 1 exit /b 1
%FFM_CARGO_COMMAND% clippy --all-targets --features test-helpers -- -D warnings
if errorlevel 1 exit /b 1
%FFM_CARGO_COMMAND% clippy --all-targets --features test-helpers,s3 -- -D warnings
if errorlevel 1 exit /b 1
goto end

:coverage
call :check_cargo || exit /b 1
echo Generating test coverage report...
%FFM_CARGO_COMMAND% llvm-cov --no-rustc-wrapper --features test-helpers --html
if errorlevel 1 exit /b 1
echo Coverage report saved to target\llvm-cov\html\index.html
goto end

:clean
call :check_cargo || exit /b 1
echo Cleaning build artifacts...
%FFM_CARGO_COMMAND% clean
if errorlevel 1 exit /b 1
echo Clean complete!
goto end

:install
call :check_cargo || exit /b 1
echo Installing FunnyFileManager to Cargo bin...
%FFM_CARGO_COMMAND% install --path . --features s3 --force
if errorlevel 1 exit /b 1
echo Install complete!
goto end

:profile
if "%~2"=="" (
    call "%~dp0x.cmd"
) else (
    for /f "tokens=1,*" %%A in ("%*") do call "%~dp0x.cmd" %%B
)
exit /b %ERRORLEVEL%

:colorer
REM Install Colorer: the engine Far's FarColorer plugin uses, plus Far's schemes.
set "COLORER_HOME=%USERPROFILE%\.local\share\ffm"
set "COLORER_LIB=%COLORER_HOME%\Colorer-library"
set "COLORER_SCHEMES=%COLORER_HOME%\Colorer-schemes"

where cmake >nul 2>&1
if errorlevel 1 (
    echo cmake is required to build Colorer. Install it from https://cmake.org/download/
    exit /b 1
)
where git >nul 2>&1
if errorlevel 1 (
    echo git is required to fetch Colorer.
    exit /b 1
)

if not exist "%COLORER_HOME%" mkdir "%COLORER_HOME%"

if exist "%COLORER_LIB%\.git" (
    echo Updating Colorer-library...
    git -C "%COLORER_LIB%" pull --ff-only --quiet
) else (
    echo Cloning Colorer-library...
    git clone --depth 1 https://github.com/colorer/Colorer-library "%COLORER_LIB%"
    if errorlevel 1 exit /b 1
)

echo Building Colorer-library ^(this takes a few minutes^)...
cmake -S "%COLORER_LIB%" -B "%COLORER_LIB%\_build" -DCOLORER_BUILD_TOOLS=OFF -DCOLORER_BUILD_TEST=OFF
if errorlevel 1 (
    echo CMake configure failed.
    exit /b 1
)
cmake --build "%COLORER_LIB%\_build" --config Release --parallel
if errorlevel 1 exit /b 1

if exist "%COLORER_SCHEMES%\.git" (
    echo Updating the syntax schemes...
    git -C "%COLORER_SCHEMES%" pull --ff-only --quiet
) else (
    echo Cloning the syntax schemes...
    git clone --depth 1 https://github.com/colorer/Colorer-schemes "%COLORER_SCHEMES%"
    if errorlevel 1 exit /b 1
)

echo.
echo Colorer installed under %COLORER_HOME%
echo Rebuild to pick it up:  ffm.cmd build
echo.
echo The build script links the vcpkg libraries from this build by itself.
echo If your toolchain names them differently, override the list:
echo   set COLORER_LINK_LIBS=name1,name2,...
goto end

:help_error
call :print_help
exit /b 1

:help
call :print_help
goto end

:print_help
echo FunnyFileManager build script
echo.
echo Usage: ffm.cmd [command] [options]
echo.
echo Commands:
echo   build [mode] - Build debug or release version (default: debug)
echo   dev          - Build and run with incremental compilation
echo   run          - Build and run the release profile (default)
echo   release      - Build release version and run it
echo   test         - Run unit, integration, keepass, and BDD tests
echo   lint [mode]  - Run linter gate (delegates to ffm.py or fmt + clippy)
echo   coverage     - Generate test coverage report
echo   clean        - Clean build artifacts
echo   profile      - Build with symbols and run under CPU profiler
echo   colorer      - Install the Colorer engine and Far's syntax schemes
echo   install      - Rebuild and install ffm.exe to Cargo bin
echo   reinstall    - Same as install
echo   help         - Show this help message
echo.
goto :eof

:end
endlocal
exit /b 0
