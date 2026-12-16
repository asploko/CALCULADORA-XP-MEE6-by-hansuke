@echo off
setlocal
cd /d "%~dp0"
cargo test --locked || exit /b 1
cargo build --release --locked || exit /b 1
set "EXE=%CD%\target\release\MEE6-Dynamic-Insland-by-hansuke.exe"
"%ProgramFiles%\Windows Defender\MpCmdRun.exe" -Scan -ScanType 3 -File "%EXE%" || exit /b 1
echo OK: %EXE%
