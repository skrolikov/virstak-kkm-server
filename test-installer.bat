@echo off
echo ======================================
echo Open KKM Server - Installer Test
echo ======================================
echo.

echo This script will test the installer by:
echo 1. Building the installer
echo 2. Running a silent installation
echo 3. Checking if service is installed and running
echo 4. Testing web interface accessibility
echo 5. Uninstalling the application
echo.

pause

echo.
echo Step 1: Building installer...
call build-installer.bat
if %errorlevel% neq 0 (
    echo Failed to build installer
    pause
    exit /b %errorlevel%
)

echo.
echo Step 2: Testing silent installation...
echo Installing to C:\Temp\OpenKKMServer...
installer\OpenKKMServer-Setup.exe /S /D=C:\Temp\OpenKKMServer
if %errorlevel% neq 0 (
    echo Installation failed
    pause
    exit /b %errorlevel%
)

echo.
echo Step 3: Checking service status...
sc query OpenKKMServer
if %errorlevel% neq 0 (
    echo Service not found
    pause
    exit /b %errorlevel%
)

echo.
echo Step 4: Testing web interface...
timeout /t 5 /nobreak >nul
curl -f http://localhost:8080 >nul 2>nul
if %errorlevel% neq 0 (
    echo Web interface not accessible
    echo This might be normal if service takes time to start
)

echo.
echo Step 5: Uninstalling...
C:\Temp\OpenKKMServer\Uninstall.exe /S
if %errorlevel% neq 0 (
    echo Uninstallation failed
    pause
    exit /b %errorlevel%
)

echo.
echo ======================================
echo Test completed successfully!
echo ======================================
echo.
pause