@echo off
echo Building Open KKM Server...
echo.

echo Step 1: Building Rust backend...
cargo build --release
if %errorlevel% neq 0 (
    echo Failed to build Rust backend
    exit /b %errorlevel%
)

echo.
echo Step 2: Installing frontend dependencies...
cd frontend
call npm install
if %errorlevel% neq 0 (
    echo Failed to install frontend dependencies
    cd ..
    exit /b %errorlevel%
)

echo.
echo Step 3: Building frontend...
call npm run build
if %errorlevel% neq 0 (
    echo Failed to build frontend
    cd ..
    exit /b %errorlevel%
)
cd ..

echo.
echo ======================================
echo Build completed successfully!
echo ======================================
echo.
echo Backend binary: target\release\open-kkm-server.exe
echo Frontend built to: wwwroot\
echo.
echo To run the server:
echo   target\release\open-kkm-server.exe
echo.
echo Or for development:
echo   cargo run
echo.
pause
