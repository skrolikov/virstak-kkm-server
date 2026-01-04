@echo off
echo ====================================
echo Open KKM Server - Service Installer
echo ====================================
echo.

REM Check for admin rights
net session >nul 2>&1
if %errorLevel% neq 0 (
    echo Error: This script requires administrator privileges
    echo Please run as administrator
    pause
    exit /b 1
)

echo Building release version...
cargo build --release
if %errorlevel% neq 0 (
    echo Failed to build project
    pause
    exit /b %errorlevel%
)

echo.
echo Installing Windows Service...
target\release\open-kkm-server.exe --install-service
if %errorlevel% neq 0 (
    echo Failed to install service
    pause
    exit /b %errorlevel%
)

echo.
echo Starting service...
sc start OpenKKMServer

echo.
echo ====================================
echo Service installed successfully!
echo ====================================
echo.
echo Service Name: OpenKKMServer
echo Status: Running
echo Web Interface: http://localhost:8080
echo.
echo To manage the service:
echo - Services.msc (Windows Services Manager)
echo - sc start/stop OpenKKMServer
echo - Get-Service OpenKKMServer (PowerShell)
echo.
pause
