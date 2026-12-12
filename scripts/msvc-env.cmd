@echo off
rem Shared MSVC environment for PromptFloat builds.
rem VS 2026 Build Tools are not yet auto-detected by cc-rs 1.14 on this host,
rem so inject the Windows SDK/MSVC include paths explicitly and disable
rem cc-rs' defaults (which include flags that make c1.dll fail here).
call "C:\Program Files (x86)\Microsoft Visual Studio\18\BuildTools\VC\Auxiliary\Build\vcvars64.bat" >nul
if errorlevel 1 exit /b 1

if not defined PROMPTFLOAT_MSVC_INC set "PROMPTFLOAT_MSVC_INC=D:\vscode\.toolchains\vs\VC\Tools\MSVC\14.52.37025\include"
if not defined PROMPTFLOAT_SDK_INC set "PROMPTFLOAT_SDK_INC=D:\vscode\.toolchains\sdk\Include\10.0.26100.0"

if not defined CFLAGS set "CFLAGS=/I%PROMPTFLOAT_MSVC_INC% /I%PROMPTFLOAT_SDK_INC%\ucrt /I%PROMPTFLOAT_SDK_INC%\shared /I%PROMPTFLOAT_SDK_INC%\um /MD /O2"
if not defined CXXFLAGS set "CXXFLAGS=%CFLAGS%"
if not defined CRATE_CC_NO_DEFAULTS set "CRATE_CC_NO_DEFAULTS=1"
exit /b 0
