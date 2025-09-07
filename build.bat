@echo off
echo Building Excel Clone...

REM Check if wasm-pack is installed
where wasm-pack >nul 2>&1
if %errorlevel% neq 0 (
    echo Installing wasm-pack...
    curl -L https://github.com/rustwasm/wasm-pack/releases/download/v0.12.1/wasm-pack-init.exe -o wasm-pack-init.exe
    wasm-pack-init.exe
    del wasm-pack-init.exe
)

REM Build the WASM frontend
echo Building WASM frontend...
cd excel-frontend
call wasm-pack build --target web --out-dir ../pkg
cd ..

echo.
echo Build complete!
echo To run: python -m http.server 8000
echo Or use: powershell -ExecutionPolicy Bypass -File serve.ps1
pause