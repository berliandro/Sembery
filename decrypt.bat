@echo off
setlocal
title Sembery - Decrypt client data
cd /d "%~dp0"

rem One-click wrapper: decrypts data\clients\*.age into data\plaintext\.
rem The private key path is supplied silently; set SEMBERY_KEY first to override it.
if not defined SEMBERY_KEY set "SEMBERY_KEY=%USERPROFILE%\.config\sembery\age.key"
if not exist "%SEMBERY_KEY%" (
  echo [Sembery] Private key not found.
  echo [Sembery] Put your age.key file here: %USERPROFILE%\.config\sembery\age.key
  echo [Sembery] Then double-click decrypt.bat again.
  echo.
  pause
  exit /b 1
)
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0data\scripts\decrypt-data.ps1" -IdentityFile "%SEMBERY_KEY%"
set "RC=%ERRORLEVEL%"
echo.
if not "%RC%"=="0" (
  echo [Sembery] Decrypt FAILED. Read the message above.
) else (
  echo [Sembery] Done. Decrypted files are in data\plaintext\
)
echo.
pause
exit /b %RC%
