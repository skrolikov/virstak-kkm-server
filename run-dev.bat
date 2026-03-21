@echo off
echo Starting Open KKM Server in development mode...
echo.
echo Starting backend (Rust)...
start "Backend" cmd /k "cargo run --bin open-kkm-server"

timeout /t 3

echo Starting frontend (Vite dev server)...
cd frontend
start "Frontend" cmd /k "npm run dev"

echo.
echo ======================================
echo Development servers started!
echo ======================================
echo.
echo Backend: http://localhost:8080
echo Frontend: http://localhost:5173
echo.
echo Press any key to exit...
pause > nul
