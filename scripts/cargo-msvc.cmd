@echo off
call "%~dp0msvc-env.cmd"
if errorlevel 1 exit /b 1
"C:\Users\qwelo\.cargo\bin\cargo.exe" %*
exit /b %ERRORLEVEL%
