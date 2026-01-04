@echo off
echo ======================================
echo Open KKM Server - Service Uninstaller
echo ======================================
echo.

REM Check for admin rights
net session >nul 2>&1
if %errorLevel% neq 0 (
    echo Error: This script requires administrator privileges
    echo Please run as administrator
    pause
    exit /b 1
)

echo Uninstalling Windows Service...
target\release\open-kkm-server.exe --uninstall-service
if %errorlevel% neq 0 (
    echo Failed to uninstall service
    pause
    exit /b %errorlevel%
)

echo.
echo ======================================
echo Service uninstalled successfully!
echo ======================================
echo.
pause
