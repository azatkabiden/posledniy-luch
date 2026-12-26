@echo off
rem Собрать (если нужно) и запустить игру.
chcp 65001 >nul
cd /d "%~dp0"
where cargo >nul 2>nul || (echo Сначала поставьте Rust: https://rustup.rs & pause & exit /b 1)
if not exist target\release\luch.exe echo Первая сборка займёт несколько минут...
cargo build --release -q -p app || (pause & exit /b 1)
target\release\luch.exe %*
