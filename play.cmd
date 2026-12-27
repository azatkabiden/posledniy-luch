@echo off
rem Build the game if needed and run it.
chcp 65001 >nul
cd /d "%~dp0"
where cargo >nul 2>nul || (echo Install Rust first: https://rustup.rs & pause & exit /b 1)
if not exist target\release\luch.exe echo The first build takes a few minutes...
cargo build --release -q -p app || (pause & exit /b 1)
target\release\luch.exe %*
