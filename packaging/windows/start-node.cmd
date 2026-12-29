@echo off
rem A node of the SMOL test network. Close the window (or Ctrl+C) to stop it cleanly.
title SMOL node (test network) - keep this window open
set "PATH=%~dp0;%PATH%"
smold.exe -testnet4 -natpmp=0 -listenonion=0
if errorlevel 1 pause
