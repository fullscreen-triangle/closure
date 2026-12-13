@echo off
rem Install the finance extension bundled with Closure as a uv tool, with its command in this
rem folder (on PATH since Closure was installed). Safe to run again: it reinstalls. What uv
rem says is kept in finance-install.log beside the program.
setlocal
set "UV_TOOL_BIN_DIR=%~dp0"
rem Keep the tool, its environment and its Python inside Closure's folder, apart from any
rem uv tools the user has installed.
set "UV_TOOL_DIR=%~dp0..\tools"
set "UV_PYTHON_INSTALL_DIR=%~dp0..\python"
rem Only a Python uv manages there: an installer may not follow the links other Pythons sit behind.
set "UV_PYTHON_PREFERENCE=only-managed"
set "LOG=%~dp0..\finance-install.log"
cd /d "%~dp0.."
set "STATUS=1"
for %%w in ("%~dp0..\wheels\dcat_ap_plus_finance-*.whl") do (
  "%~dp0uv.exe" tool install --force --python 3.13 "%%~fw" > "%LOG%" 2>&1
  call set "STATUS=%%ERRORLEVEL%%"
)
exit /b %STATUS%
