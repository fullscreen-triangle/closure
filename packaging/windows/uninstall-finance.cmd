@echo off
rem Remove the finance extension that Closure installed.
setlocal
set "UV_TOOL_BIN_DIR=%~dp0"
rem Keep the tool, its environment and its Python inside Closure's folder, apart from any
rem uv tools the user has installed.
set "UV_TOOL_DIR=%~dp0..\tools"
set "UV_PYTHON_INSTALL_DIR=%~dp0..\python"
"%~dp0uv.exe" tool uninstall dcat-ap-plus-finance >nul 2>&1
exit /b 0
