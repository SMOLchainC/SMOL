@echo off
title SMOL wallet (smolw)
set "PATH=%~dp0;%PATH%"
cd /d "%~dp0"
smolw.exe --help
echo.
echo Type commands here, for example:  smolw balance
cmd /k
