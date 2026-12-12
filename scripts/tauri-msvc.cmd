@echo off
call "%~dp0msvc-env.cmd"
if errorlevel 1 exit /b 1
if not defined PROMPTFLOAT_WEBVIEW_DATA_DIR set "PROMPTFLOAT_WEBVIEW_DATA_DIR=D:\vscode\.promptfloat-webview2"
if not defined TMP set "TMP=D:\vscode\PromptFloat\.tmp"
if not defined TEMP set "TEMP=D:\vscode\PromptFloat\.tmp"
set "TMP=D:\vscode\PromptFloat\.tmp"
set "TEMP=D:\vscode\PromptFloat\.tmp"
cd /d "%~dp0.."
call npm.cmd run tauri -- %*
exit /b %ERRORLEVEL%
