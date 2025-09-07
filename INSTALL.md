# Installation Guide - Excel Clone

## Prerequisites Installation (Windows)

### Quick Install (Recommended)

Run this PowerShell command to install all dependencies:

```powershell
.\install-dependencies.ps1
```

This will install:
- ✅ Rust programming language
- ✅ wasm-pack (for WebAssembly compilation)
- ✅ wasm32-unknown-unknown target
- ✅ Python (optional, for web server)

### Manual Installation

If the automatic installer doesn't work:

#### 1. Install Rust

Download and run the installer from: https://rustup.rs

Or via PowerShell:
```powershell
# Download installer
Invoke-WebRequest -Uri "https://win.rustup.rs/x86_64" -OutFile "rustup-init.exe"

# Run installer
.\rustup-init.exe -y

# Delete installer
Remove-Item rustup-init.exe

# Restart PowerShell after installation
```

#### 2. Install wasm-pack

After Rust is installed:

```powershell
cargo install wasm-pack
```

Or download directly:
```powershell
# Download wasm-pack
$url = "https://github.com/rustwasm/wasm-pack/releases/download/v0.13.1/wasm-pack-v0.13.1-x86_64-pc-windows-msvc.zip"
Invoke-WebRequest -Uri $url -OutFile "wasm-pack.zip"

# Extract to cargo bin directory
Expand-Archive -Path "wasm-pack.zip" -DestinationPath "."
Move-Item "wasm-pack.exe" "$env:USERPROFILE\.cargo\bin\"

# Clean up
Remove-Item "wasm-pack.zip"
```

#### 3. Add wasm32 target

```powershell
rustup target add wasm32-unknown-unknown
```

#### 4. Install Python (Optional)

Download from: https://www.python.org/downloads/

Or use winget:
```powershell
winget install Python.Python.3.12
```

## Building the Project

Once dependencies are installed:

```powershell
# Build the WebAssembly module
.\build.ps1
```

## Running the Application

```powershell
# Start the web server
.\serve.ps1
```

Then open http://localhost:8000 in your browser.

## Troubleshooting

### "rustc not found"
- Restart PowerShell after installing Rust
- Check PATH: `$env:PATH` should include `$env:USERPROFILE\.cargo\bin`

### "wasm-pack not found"
- Run: `cargo install wasm-pack`
- Or run: `.\install-dependencies.ps1`

### Build fails with "target not found"
- Run: `rustup target add wasm32-unknown-unknown`

### Permission errors
- Run PowerShell as Administrator
- Or adjust execution policy: `Set-ExecutionPolicy -ExecutionPolicy RemoteSigned -Scope CurrentUser`

## Verification

Check all tools are installed:

```powershell
rustc --version
cargo --version
wasm-pack --version
python --version  # optional
```

All should return version numbers if properly installed.