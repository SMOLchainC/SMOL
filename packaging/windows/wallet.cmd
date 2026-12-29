@echo off
title SMOL wallet (smolw)
set "PATH=%~dp0;%PATH%"
cd /d "%~dp0"
smolw.exe --help
echo.
echo Type commands here. First time:  smolw create
echo Then:  smolw address   smolw balance   (balance and send need the node running)
cmd /k
