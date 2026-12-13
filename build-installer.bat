@echo off
setlocal
echo ======================================
echo Open KKM Server - Installer Builder
echo ======================================
echo.

REM GNU toolchain for host build (MSVC linker is not installed on this machine)
set "RUSTUP_TOOLCHAIN=stable-x86_64-pc-windows-gnu"
set "BUILD_TARGET=i686-pc-windows-gnu"
set "TARGET_DIR=target\%BUILD_TARGET%\release"

REM Check if NSIS is installed
where makensis >nul 2>nul
if %errorlevel% neq 0 (
    if exist "C:\Program Files (x86)\NSIS\makensis.exe" (
        set "PATH=C:\Program Files (x86)\NSIS;%PATH%"
    ) else (
        echo Error: NSIS is not installed or not in PATH
        echo Install with: winget install --id NSIS.NSIS
        pause
        exit /b 1
    )
)

echo Step 1: Building release version...
cargo build --release --target %BUILD_TARGET%
if %errorlevel% neq 0 (
    echo Failed to build Rust backend
    pause
    exit /b %errorlevel%
)

if not exist "%TARGET_DIR%\open-kkm-server.exe" (
    echo Error: %TARGET_DIR%\open-kkm-server.exe not found
    pause
    exit /b 1
)
if not exist "%TARGET_DIR%\open-kkm-server-tray.exe" (
    echo Error: %TARGET_DIR%\open-kkm-server-tray.exe not found
    pause
    exit /b 1
)
if not exist "target\release" mkdir "target\release"
copy /y "%TARGET_DIR%\open-kkm-server.exe" "target\release\" >nul
copy /y "%TARGET_DIR%\open-kkm-server-tray.exe" "target\release\" >nul

echo.
echo Step 2: Building frontend...
cd frontend
call pnpm install --frozen-lockfile
if %errorlevel% neq 0 (
    echo Failed to install frontend dependencies
    cd ..
    pause
    exit /b %errorlevel%
)
call pnpm run build
if %errorlevel% neq 0 (
    echo Failed to build frontend
    cd ..
    pause
    exit /b %errorlevel%
)
cd ..

echo.
echo Step 3: Copying frontend build to wwwroot...
if not exist "frontend\build" (
    echo Error: Frontend build directory not found
    pause
    exit /b 1
)
if exist "wwwroot" rmdir /s /q wwwroot
xcopy /E /I /Y "frontend\build\*" "wwwroot\" >nul
if %errorlevel% neq 0 (
    echo Failed to copy frontend build files
    pause
    exit /b %errorlevel%
)

echo.
echo Step 4: Preparing data and config...
if not exist "data" mkdir data
if not exist "data\data.db" (
    > "data\data.db" echo
    echo Created data\data.db stub (server runs migrations on first start)
)
if not exist "config\settings.json" (
    echo Error: config\settings.json missing
    pause
    exit /b 1
)

echo.
echo Step 5: Verifying build artifacts...
if not exist "wwwroot\index.html" (
    echo Error: Frontend build failed - wwwroot\index.html not found
    pause
    exit /b 1
)
if not exist "target\release\open-kkm-server.exe" (
    echo Error: Backend build failed - target\release\open-kkm-server.exe not found
    pause
    exit /b 1
)
if not exist "target\release\open-kkm-server-tray.exe" (
    echo Error: Backend build failed - target\release\open-kkm-server-tray.exe not found
    pause
    exit /b 1
)
if not exist "installer\icon.ico" (
    echo Error: Icon file not found - installer\icon.ico missing
    pause
    exit /b 1
)

echo.
echo Step 6: Creating installer...
cd installer
makensis installer.nsi
if %errorlevel% neq 0 (
    echo Failed to create installer
    cd ..
    pause
    exit /b %errorlevel%
)
cd ..

echo.
echo ======================================
echo Installer created successfully!
echo ======================================
echo.
echo Installer location: installer\OpenKKMServer-Setup.exe
echo.
echo To install the application:
echo   Run installer\OpenKKMServer-Setup.exe as administrator
echo.
pause
