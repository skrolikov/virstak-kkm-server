@echo off
echo Starting Open KKM Server with System Tray icon...
echo.
echo Right-click the tray icon to access options:
echo - Open Web Interface
echo - Status
echo - Exit
echo.
target\release\open-kkm-server.exe --tray
