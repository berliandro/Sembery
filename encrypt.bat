@echo off
setlocal
title Sembery - Encrypt client data
cd /d "%~dp0"

rem One-click wrapper: encrypts everything in data\plaintext\ into data\clients\*.age
rem for BOTH recipients (data\keys\*.pub). Encrypting needs no private key.
if not exist "data\plaintext" mkdir "data\plaintext"
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0data\scripts\encrypt-data.ps1"
set "RC=%ERRORLEVEL%"
echo.
if not "%RC%"=="0" (
  echo [Sembery] Encrypt FAILED. Read the message above.
) else (
  echo [Sembery] Done. Encrypted .age files are in data\clients\
  echo [Sembery] Share or commit those .age files.
)
echo.
pause
exit /b %RC%
