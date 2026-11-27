@echo off
cargo build --target wasm32-unknown-unknown --release
if errorlevel 1 exit /b 1
wasm-bindgen --target web --out-dir pkg target\wasm32-unknown-unknown\release\veriq.wasm
echo.
echo Termine : le dossier pkg est pret.