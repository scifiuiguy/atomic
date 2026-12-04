@echo off
setlocal EnableExtensions

REM Phase 0.1: forma glyph batch + devlog hero PNG/GIF (see docs/devlog/CAPTURE.md)
cd /d "%~dp0.." || exit /b 1
set "REPO_ROOT=%CD%"
set "ATOMIC_REPO_ROOT=%REPO_ROOT%"
set "FORMA_BIN=%REPO_ROOT%\tools\forma\target\release\forma.exe"

where cargo >nul 2>&1
if errorlevel 1 (
  if exist "%USERPROFILE%\.cargo\bin\cargo.exe" (
    set "PATH=%USERPROFILE%\.cargo\bin;%PATH%"
  ) else (
    echo ERROR: cargo not on PATH and not found at %%USERPROFILE%%\.cargo\bin
    echo Install Rust from https://rustup.rs then open a new terminal or sign out and back in.
    exit /b 1
  )
)

echo === Atomic devlog capture ===
echo Repo: %REPO_ROOT%
echo.

echo [1/4] Submodule tools/forma ...
git submodule update --init tools/forma
if errorlevel 1 goto :fail

echo [2/4] Build forma CLI ...
cargo build --release -p forma-cli --manifest-path tools/forma/Cargo.toml
if errorlevel 1 goto :fail
if not exist "%FORMA_BIN%" (
  echo ERROR: missing %FORMA_BIN%
  goto :fail
)

echo [3/4] Build tools + glyph batch ...
cargo build --release -p atomic-glyph -p devlog-viewer
if errorlevel 1 goto :fail
cargo run -p atomic-glyph --release -- batch --manifest devlog/samples/glyph_manifest.json
if errorlevel 1 goto :fail

echo [4/4] Render hero still + GIF ...
if defined FFMPEG (
  cargo run -p devlog-viewer --release -- --ffmpeg "%FFMPEG%"
) else (
  cargo run -p devlog-viewer --release
)
if errorlevel 1 goto :fail

echo.
echo Done.
echo   %REPO_ROOT%\devlog\out\hero.png
if exist "%REPO_ROOT%\devlog\out\hero.gif" echo   %REPO_ROOT%\devlog\out\hero.gif
endlocal
exit /b 0

:fail
echo.
echo FAILED with exit code %errorlevel%
endlocal
exit /b 1