 @echo off
echo ======================================
echo Open KKM Server - Installer Builder
echo ======================================
echo.

REM Check if NSIS is installed
where makensis >nul 2>nul
if %errorlevel% neq 0 (
    echo Error: NSIS is not installed or not in PATH
    echo.
    echo To install NSIS:
    echo 1. Download from: https://nsis.sourceforge.io/Download
    echo 2. Install the NSIS package
    echo 3. Make sure 'makensis' is in your PATH
    echo.
    echo Alternatively, you can run the installer manually:
    echo   cd installer
    echo   "C:\Program Files (x86)\NSIS\makensis.exe" installer.nsi
    echo.
    pause
    exit /b 1
)

echo Step 1: Building release version...
cargo build --release
if %errorlevel% neq 0 (
    echo Failed to build Rust backend
    pause
    exit /b %errorlevel%
)

echo.
echo Step 2: Installing frontend dependencies...
cd frontend
call pnpm install
if %errorlevel% neq 0 (
    echo Failed to install frontend dependencies
    cd ..
    pause
    exit /b %errorlevel%
)

echo.
echo Step 3: Building frontend...
call pnpm run build
if %errorlevel% neq 0 (
    echo Failed to build frontend
    cd ..
    pause
    exit /b %errorlevel%
)
cd ..

echo.
echo Step 4: Copying frontend build to wwwroot...
if not exist "frontend\build" (
    echo Error: Frontend build directory not found - frontend\build missing
    pause
    exit /b 1
)
if exist "wwwroot" (
    rmdir /s /q wwwroot
)
xcopy /E /I /Y "frontend\build\*" "wwwroot\"
if %errorlevel% neq 0 (
    echo Failed to copy frontend build files
    pause
    exit /b %errorlevel%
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
if not exist "data\data.db" (
    echo Error: Database file not found - data\data.db missing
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