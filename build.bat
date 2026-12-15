@echo off
setlocal enabledelayedexpansion

echo =========================================================
echo   MEE6 XP Planner (Rust) - Build Ultra-Compacto (.exe)
echo =========================================================

where cargo >nul 2>nul
if errorlevel 1 (
    echo ERRO: Rust/Cargo nao encontrado no PATH.
    echo Instale o Rust em: https://rustup.rs/
    pause
    exit /b 1
)

echo [1/3] Executando testes unitarios...
cargo test
if errorlevel 1 (
    echo ERRO: Um ou mais testes falharam.
    pause
    exit /b 1
)

echo [2/3] Compilando binario release ultra-compacto (LTO + opt-level=z + strip)...
cargo build --release
if errorlevel 1 (
    echo ERRO: Falha na compilacao release.
    pause
    exit /b 1
)

set "EXE_PATH=target\release\CALCULADORA-XP-MEE6-by-hansuke.exe"

where upx >nul 2>nul
if not errorlevel 1 (
    echo [3/3] UPX detectado! Comprimindo ainda mais o executavel...
    upx --best --lzma "%EXE_PATH%"
) else (
    echo [3/3] UPX nao encontrado ^(opcional^). Pulando compressao extra.
)

for %%A in ("%EXE_PATH%") do set "EXE_SIZE=%%~zA"
echo.
echo =========================================================
echo   Build concluido com sucesso!
echo   Executavel: %EXE_PATH%
echo   Tamanho: %EXE_SIZE% bytes
echo =========================================================
pause
