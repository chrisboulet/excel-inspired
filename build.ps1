# Build script for Windows PowerShell

Write-Host "=== Excel Clone Build Script ===" -ForegroundColor Cyan
Write-Host ""

# Function to check if a command exists
function Test-Command {
    param($Command)
    try {
        Get-Command $Command -ErrorAction Stop | Out-Null
        return $true
    } catch {
        return $false
    }
}

# Check for Rust
if (-not (Test-Command "rustc")) {
    Write-Host "✗ Rust is not installed!" -ForegroundColor Red
    Write-Host "Please run: .\install-dependencies.ps1" -ForegroundColor Yellow
    Write-Host "Or install Rust manually from: https://rustup.rs" -ForegroundColor Yellow
    exit 1
}

# Check for wasm-pack
if (-not (Test-Command "wasm-pack")) {
    Write-Host "✗ wasm-pack is not installed!" -ForegroundColor Red
    Write-Host "Please run: .\install-dependencies.ps1" -ForegroundColor Yellow
    Write-Host "Or install with: cargo install wasm-pack" -ForegroundColor Yellow
    exit 1
}

Write-Host "✓ All dependencies found" -ForegroundColor Green
Write-Host ""

# Build the WASM frontend
Write-Host "Building WASM frontend..." -ForegroundColor Yellow
Set-Location excel-frontend
wasm-pack build --target web --out-dir ../pkg
Set-Location ..

Write-Host "Build complete!" -ForegroundColor Green
Write-Host "To run the application:" -ForegroundColor Cyan
Write-Host "  python -m http.server 8000" -ForegroundColor White
Write-Host "Or use the included serve.ps1 script" -ForegroundColor White