# Build script for Windows PowerShell

Write-Host "Building Excel Clone..." -ForegroundColor Green

# Check if wasm-pack is installed
try {
    wasm-pack --version | Out-Null
    Write-Host "wasm-pack found" -ForegroundColor Cyan
} catch {
    Write-Host "Installing wasm-pack..." -ForegroundColor Yellow
    # Download and install wasm-pack for Windows
    Invoke-WebRequest https://github.com/rustwasm/wasm-pack/releases/download/v0.12.1/wasm-pack-init.exe -OutFile wasm-pack-init.exe
    .\wasm-pack-init.exe
    Remove-Item wasm-pack-init.exe
}

# Build the WASM frontend
Write-Host "Building WASM frontend..." -ForegroundColor Yellow
Set-Location excel-frontend
wasm-pack build --target web --out-dir ../pkg
Set-Location ..

Write-Host "Build complete!" -ForegroundColor Green
Write-Host "To run the application:" -ForegroundColor Cyan
Write-Host "  python -m http.server 8000" -ForegroundColor White
Write-Host "Or use the included serve.ps1 script" -ForegroundColor White