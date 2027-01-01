@echo off
rem Last modified : 01.01.2027
rem Author : Nicolas Richard
rem Brief : Launch Tars from the current Windows profile

if not exist "%LOCALAPPDATA%\Programs\Tars\Tars.exe" exit /b 1
start "" "%LOCALAPPDATA%\Programs\Tars\Tars.exe"
