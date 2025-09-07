#!/bin/bash

echo "Building Excel Clone..."

# Install wasm-pack if not installed
if ! command -v wasm-pack &> /dev/null; then
    echo "Installing wasm-pack..."
    curl https://rustwasm.github.io/wasm-pack/installer/init.sh -sSf | sh
fi

# Build the WASM frontend
echo "Building WASM frontend..."
cd excel-frontend
wasm-pack build --target web --out-dir ../pkg
cd ..

echo "Build complete! Open index.html in a web server to run the application."
echo "You can use: python3 -m http.server 8000"