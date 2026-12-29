@echo off
rem Mines test coins of the SMOL test network to your wallet, with one processor core.
title SMOL mining (test network) - close the window to stop
set "PATH=%~dp0;%PATH%"
rem The node may still be starting: keep trying for about half a minute.
set TRIES=0
:wait
smol-cli.exe -testnet4 getblockcount >nul 2>&1
if not errorlevel 1 goto ready
set /a TRIES+=1
if %TRIES% EQU 1 echo Waiting for the node...
if %TRIES% GEQ 10 (
  echo The node is not running: open "SMOL node" first, then this window again.
  goto end
)
ping -n 2 127.0.0.1 >nul
goto wait
:ready
if not exist "%APPDATA%\smol-wallet\wallet.json" (
  echo No wallet yet: creating one. Write down the 24 words it shows.
  smolw.exe create
  if errorlevel 1 goto end
  pause
  cls
)
set "ADDRESS="
for /f "delims=" %%a in ('smolw.exe address') do set "ADDRESS=%%a"
if not "%ADDRESS:~0,6%"=="tsmol1" (
  echo Your wallet is not a test network wallet: see README.txt.
  goto end
)
echo Mining to %ADDRESS%
echo A block takes from a few seconds to a few minutes.
:loop
smol-cli.exe -testnet4 -rpcclienttimeout=0 generatetoaddress 1 %ADDRESS% 5000000 > "%TEMP%\smol-mine.txt"
if errorlevel 1 (
  echo The node stopped answering.
  goto end
)
findstr "0000" "%TEMP%\smol-mine.txt" >nul
if not errorlevel 1 (
  for /f %%h in ('smol-cli.exe -testnet4 getblockcount') do echo %TIME:~0,8%  block %%h mined
)
goto loop
:end
del "%TEMP%\smol-mine.txt" 2>nul
pause
