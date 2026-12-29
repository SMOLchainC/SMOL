@echo off
rem The SMOL menu: opens the miner, the wallet or the node, each in its own window.
title SMOL (test release)
set "PATH=%~dp0;%PATH%"
cd /d "%~dp0"
:menu
cls
echo.
echo   SMOL, TEST release: test coins only, the main network is not open yet.
echo.
echo     1  Mine test coins (starts the node too)
echo     2  Wallet (smolw)
echo     3  Node only
echo     4  How to start (README)
echo     Q  Close this menu
echo.
choice /c 1234Q /n /m "  Press 1, 2, 3, 4 or Q: "
if errorlevel 5 goto :eof
if errorlevel 4 goto readme
if errorlevel 3 goto node
if errorlevel 2 goto wallet
start "SMOL mining" cmd /c mine.cmd
goto menu
:wallet
start "SMOL wallet" cmd /c wallet.cmd
goto menu
:node
tasklist /nh /fi "imagename eq smold.exe" 2>nul | findstr /i "smold.exe" >nul
if errorlevel 1 (
  start "SMOL node" cmd /c start-node.cmd
) else (
  echo   The node is already running.
  ping -n 3 127.0.0.1 >nul
)
goto menu
:readme
start "" "%~dp0README.txt"
goto menu
