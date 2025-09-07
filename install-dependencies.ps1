# Installation script for all dependencies on Windows

Write-Host "=== Excel Clone Dependencies Installer ===" -ForegroundColor Cyan
Write-Host ""

# Check if running as Administrator
$isAdmin = ([Security.Principal.WindowsPrincipal] [Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole] "Administrator")

if (-not $isAdmin) {
    Write-Host "WARNING: Not running as Administrator. Some installations might fail." -ForegroundColor Yellow
    Write-Host "Consider running PowerShell as Administrator." -ForegroundColor Yellow
    Write-Host ""
}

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

# 1. Check and install Rust
Write-Host "Checking Rust installation..." -ForegroundColor Yellow
if (Test-Command "rustc") {
    $rustVersion = rustc --version
    Write-Host "✓ Rust is installed: $rustVersion" -ForegroundColor Green
} else {
    Write-Host "✗ Rust not found. Installing..." -ForegroundColor Red
    Write-Host "Downloading Rust installer..." -ForegroundColor Cyan
    
    # Download rustup-init.exe
    $rustupUrl = "https://win.rustup.rs/x86_64"
    $rustupPath = "$env:TEMP\rustup-init.exe"
    
    try {
        Invoke-WebRequest -Uri $rustupUrl -OutFile $rustupPath
        Write-Host "Running Rust installer..." -ForegroundColor Cyan
        Start-Process -FilePath $rustupPath -ArgumentList "-y" -Wait
        Remove-Item $rustupPath
        
        # Add to PATH for current session
        $env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"
        
        Write-Host "✓ Rust installed successfully!" -ForegroundColor Green
        Write-Host "  You may need to restart your terminal for PATH changes." -ForegroundColor Yellow
    } catch {
        Write-Host "✗ Failed to install Rust. Please install manually from https://rustup.rs" -ForegroundColor Red
        exit 1
    }
}

# 2. Check and install wasm-pack
Write-Host ""
Write-Host "Checking wasm-pack installation..." -ForegroundColor Yellow
if (Test-Command "wasm-pack") {
    $wasmPackVersion = wasm-pack --version
    Write-Host "✓ wasm-pack is installed: $wasmPackVersion" -ForegroundColor Green
} else {
    Write-Host "✗ wasm-pack not found. Installing..." -ForegroundColor Red
    
    # Method 1: Try cargo install (if Rust is available)
    if (Test-Command "cargo") {
        Write-Host "Installing wasm-pack via cargo..." -ForegroundColor Cyan
        cargo install wasm-pack
        
        if (Test-Command "wasm-pack") {
            Write-Host "✓ wasm-pack installed successfully!" -ForegroundColor Green
        } else {
            # Method 2: Direct download
            Write-Host "Trying direct download method..." -ForegroundColor Yellow
            $wasmPackUrl = "https://github.com/rustwasm/wasm-pack/releases/download/v0.13.1/wasm-pack-v0.13.1-x86_64-pc-windows-msvc.zip"
            $wasmPackZip = "$env:TEMP\wasm-pack.zip"
            $wasmPackDir = "$env:USERPROFILE\.cargo\bin"
            
            try {
                Invoke-WebRequest -Uri $wasmPackUrl -OutFile $wasmPackZip
                Expand-Archive -Path $wasmPackZip -DestinationPath $env:TEMP -Force
                Move-Item "$env:TEMP\wasm-pack.exe" $wasmPackDir -Force
                Remove-Item $wasmPackZip
                Write-Host "✓ wasm-pack installed successfully!" -ForegroundColor Green
            } catch {
                Write-Host "✗ Failed to install wasm-pack" -ForegroundColor Red
            }
        }
    } else {
        Write-Host "✗ Cargo not available. Please restart terminal after Rust installation." -ForegroundColor Red
    }
}

# 3. Check Python (optional but recommended)
Write-Host ""
Write-Host "Checking Python installation..." -ForegroundColor Yellow
if (Test-Command "python") {
    $pythonVersion = python --version
    Write-Host "✓ Python is installed: $pythonVersion" -ForegroundColor Green
} else {
    Write-Host "⚠ Python not found (optional but recommended for serving)" -ForegroundColor Yellow
    Write-Host "  You can install it from https://python.org or use the PowerShell server" -ForegroundColor Gray
}

# 4. Add wasm32 target for Rust
Write-Host ""
Write-Host "Adding wasm32 target to Rust..." -ForegroundColor Yellow
if (Test-Command "rustup") {
    rustup target add wasm32-unknown-unknown
    Write-Host "✓ wasm32 target added" -ForegroundColor Green
}

Write-Host ""
Write-Host "=== Installation Summary ===" -ForegroundColor Cyan

# Final check
$allGood = $true

if (Test-Command "rustc") {
    Write-Host "✓ Rust: OK" -ForegroundColor Green
} else {
    Write-Host "✗ Rust: Missing" -ForegroundColor Red
    $allGood = $false
}

if (Test-Command "wasm-pack") {
    Write-Host "✓ wasm-pack: OK" -ForegroundColor Green
} else {
    Write-Host "✗ wasm-pack: Missing" -ForegroundColor Red
    $allGood = $false
}

if (Test-Command "python") {
    Write-Host "✓ Python: OK" -ForegroundColor Green
} else {
    Write-Host "⚠ Python: Missing (optional)" -ForegroundColor Yellow
}

Write-Host ""
if ($allGood) {
    Write-Host "✓ All required dependencies are installed!" -ForegroundColor Green
    Write-Host "You can now run: .\build.ps1" -ForegroundColor Cyan
} else {
    Write-Host "⚠ Some dependencies are missing." -ForegroundColor Yellow
    Write-Host "Please restart PowerShell and run this script again." -ForegroundColor Yellow
}

Write-Host ""
Write-Host "Press any key to continue..."
$null = $Host.UI.RawUI.ReadKey("NoEcho,IncludeKeyDown")