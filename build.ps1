$ErrorActionPreference = 'Stop'
Push-Location $PSScriptRoot
try {
    cargo build --lib --release --locked --target wasm32-unknown-unknown
    if ($LASTEXITCODE) { throw 'Rust build failed' }
    wasm-bindgen --target web --no-typescript --out-dir web --out-name p1 target/wasm32-unknown-unknown/release/tamagotchi.wasm
    if ($LASTEXITCODE) { throw 'WASM binding generation failed' }
    python tools/standalone.py
    if ($LASTEXITCODE) { throw 'Standalone HTML packaging failed' }
} finally {
    Pop-Location
}
