@echo off
set "FD2_ASSET_PACK=%~dp0assets"
if exist "%~dp0assets\themes\modern\catalog.json" set "FD2_MODERN_THEME_PACK=%~dp0assets\themes\modern"
"%~dp0fd2.exe" %*
