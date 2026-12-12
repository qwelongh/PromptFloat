$ErrorActionPreference = "Stop"

$root = Split-Path $PSScriptRoot -Parent
$exe = Join-Path $root "src-tauri\target\release\promptfloat.exe"
if (-not (Test-Path $exe)) {
    throw "Release binary not found. Run scripts\tauri-msvc.cmd build first."
}

$stage = Join-Path $root "portable\PromptFloat"
$outDir = Join-Path $root "src-tauri\target\release\bundle\portable"
if (Test-Path (Join-Path $root "portable")) {
    Remove-Item (Join-Path $root "portable") -Recurse -Force
}
New-Item -ItemType Directory -Force $stage | Out-Null
New-Item -ItemType Directory -Force (Join-Path $stage "data") | Out-Null
New-Item -ItemType Directory -Force $outDir | Out-Null

Copy-Item $exe (Join-Path $stage "PromptFloat.exe")
Set-Content -Path (Join-Path $stage "portable.mode") -Value "" -NoNewline
Set-Content -Path (Join-Path $stage "data\README.txt") -Encoding UTF8 -Value @"
PromptFloat 绿色版数据目录。

数据库：promptfloat.db
WebView2 缓存：webview2\
API Key：api_key.bin（DPAPI 加密，仅当前 Windows 用户可解密）

删除整个 PromptFloat 文件夹即可完成卸载。
"@
Set-Content -Path (Join-Path $stage "README.txt") -Encoding UTF8 -Value @"
PromptFloat 0.1.0 绿色版

直接双击 PromptFloat.exe 运行，无需安装。
所有数据保存在本目录 data\ 下，不写 AppData、不写注册表、不写开机启动。

- 绿色版不支持开机启动。
- API Key 使用 DPAPI 加密保存在 data\api_key.bin，只能在当前 Windows 用户下解密。
- WebView2 缓存位于 data\webview2。
- 删除整个文件夹即可完成卸载。
"@

$zip = Join-Path $outDir "PromptFloat_0.1.0_x64_portable.zip"
if (Test-Path $zip) { Remove-Item $zip -Force }
Compress-Archive -Path (Join-Path $stage "*") -DestinationPath $zip -CompressionLevel Optimal
Write-Host "Portable package: $zip"
