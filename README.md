# PromptFloat

Windows 上类似 QQ 侧边隐藏的轻量 AI 工作台。鼠标靠近屏幕右侧边缘时滑出，离开后自动隐藏；中间是 TipTap 文档编辑器，底部是可展开的 AI 助手，旁边还有日期、天气和文本工具。

![PromptFloat panel](docs/final-ui.png)

## 技术栈

- **桌面**：Tauri 2 + Rust
- **前端**：React 19 + TypeScript + Vite 7 + Tailwind CSS 4
- **编辑器**：TipTap 3
- **数据库**：SQLite（`rusqlite` bundled）
- **AI**：OpenAI 兼容 Chat Completions，支持流式 SSE
- **系统能力**：Windows 原生鼠标位置检测、多显示器/DPI、系统托盘、全局快捷键、开机启动、Windows 凭据管理器

## 已实现功能

### 侧边隐藏

- 右侧/左侧停靠
- 每个显示器一个 8px 边缘触发窗口
- 全局光标轮询，不依赖浏览器焦点
- 滑入/滑出动画（默认 220ms）
- 鼠标离开延迟隐藏（默认 800ms）
- 输入、选择文本、拖动窗口时暂停自动隐藏
- 固定展开 / 取消固定
- `Esc` 立即隐藏
- 多显示器 + 每显示器 DPI 缩放 + Windows 工作区（任务栏边界）
- 防止隐藏后反复触发（离开边缘前不重新展开）

### 文档编辑器

- TipTap 富文本：标题、粗体、斜体、列表、引用、代码块、撤销/重做
- 一键复制全文 / 复制选中
- 富文本与 Markdown 源码双模式
- Markdown → HTML 预览、HTML → Markdown 导出
- 本地文档列表：新建、切换、删除
- SQLite 自动保存（防抖）
- 本地标题、内容、Markdown、修改时间持久化

### AI 助手

- Provider 名称、Base URL、Model、温度、流式开关
- API Key 通过 **Windows Credential Manager** 保存；绿色版通过 **DPAPI 加密文件**保存；SQLite、前端和日志均不存明文
- Rust 后端发起所有网络请求
- 流式 SSE 解析、停止生成
- 普通对话
- 一键动作：优化 Prompt、扩写、精简、润色、解释代码、生成代码
- 结果：复制、替换选中文字、插入当前文档、新建文档保存
- 连接测试与明确的错误提示

### 快捷工具

- 日期与时间：直接读取 Windows 本地时间，不使用 AI
- 天气：Open-Meteo 地理编码 + 实时天气；失败时明确报错
- 文本工具：JSON 格式化/压缩、Markdown 预览、去重、空白清理、大小写转换
- 编程查询：解释代码、查询参数、生成示例，交给 AI 助手处理

### 系统集成

- 系统托盘：打开、隐藏、设置、退出
- 全局快捷键：`Alt+Shift+P` 切换面板；`Ctrl+J` 打开 AI 助手；`Ctrl+K` 打开工具箱；`Ctrl+,` 打开设置
- 开机启动：通过 `tauri-plugin-autostart`（绿色版禁用）
- 关闭面板默认隐藏到后台，不退出应用
- 单实例运行

## 开发环境

必须安装：

| 工具 | 版本 |
|---|---|
| Windows | 10 22H2 / 11 |
| WebView2 Runtime | 已安装（Windows 10/11 通常自带） |
| Node.js | 24 LTS（或 22 LTS） |
| Rust | stable，`x86_64-pc-windows-msvc` |
| Visual Studio Build Tools | MSVC + Windows SDK |
| Git | 可选 |

当前机器使用 **Visual Studio 2026 Build Tools 18.13 + MSVC 14.52 + Windows SDK 10.0.26100**。`cc-rs 1.14` 还不能完整自动识别这套 2026 工具链，所以仓库提供：

- `scripts/msvc-env.cmd`：调用 `vcvars64.bat`，注入 include 路径并设置 `CRATE_CC_NO_DEFAULTS=1`
- `scripts/cargo-msvc.cmd`：带 MSVC 环境执行 cargo
- `scripts/tauri-msvc.cmd`：带 MSVC 环境执行 Tauri CLI

> 这些脚本按本机安装路径编写。换机器时修改 `msvc-env.cmd` 里的 VS/SDK 路径即可。使用标准 VS 2022 Build Tools 时通常不需要 `CRATE_CC_NO_DEFAULTS`。

## 运行

```powershell
npm install
npm run dev          # 仅前端
scripts\tauri-msvc.cmd dev
```

构建 release 和 NSIS 安装包：

```powershell
scripts\tauri-msvc.cmd build
```

产物：

- `src-tauri\target\release\promptfloat.exe`
- `src-tauri\target\release\bundle\nsis\PromptFloat_0.1.0_x64-setup.exe`

## 绿色版（便携使用）

无需安装、无需管理员权限。解压后直接运行 `PromptFloat.exe`。

所有数据位于同目录 `data\`：

- `data\promptfloat.db`：文档和设置
- `data\webview2\`：WebView2 缓存
- `data\api_key.bin`：API Key（DPAPI 加密，仅当前 Windows 用户可解密）

绿色版不写 AppData、不写注册表、不创建开机启动项，删除整个文件夹即可卸载。

生成绿色版：

```powershell
scripts\tauri-msvc.cmd build
powershell -ExecutionPolicy Bypass -File scripts\build-portable.ps1
```

产物：

- `src-tauri\target\release\bundle\portable\PromptFloat_0.1.0_x64_portable.zip`
- 解压后的目录结构：

```text
PromptFloat/
  PromptFloat.exe
  portable.mode
  README.txt
  data/
    README.txt
```

已实测：绿色版首次启动后只会在 `data\` 下生成 `promptfloat.db` 和 `webview2\`，不会修改 `%APPDATA%\PromptFloat`。

## 安装版

1. 运行 `PromptFloat_0.1.0_x64-setup.exe`。
2. 如出现“Windows 已保护你的电脑”，点击“更多信息” → “仍要运行”。
3. 安装为当前用户；当前测试机安装在 `D:\testfile\PromptFloat`。
4. 从开始菜单启动，程序默认隐藏到托盘；鼠标移动到屏幕右侧边缘或按 `Alt+Shift+P` 呼出。

## 本地数据

- 安装版：`%APPDATA%\PromptFloat\promptfloat.db`
- 绿色版：程序目录 `data\promptfloat.db`
- WebView2 数据目录：安装版 `%LOCALAPPDATA%\PromptFloat\WebView2`；绿色版 `data\webview2`
- API Key：安装版 Windows Credential Manager；绿色版 `data\api_key.bin`（DPAPI）

## 快捷键

| 快捷键 | 行为 |
|---|---|
| `Alt+Shift+P` | 全局切换面板 |
| `Ctrl+J` | 打开/关闭 AI 助手 |
| `Ctrl+K` | 打开/关闭工具箱 |
| `Ctrl+,` | 打开设置 |
| `Esc` | 关闭设置/工具箱，或立即隐藏面板 |
| `Ctrl/Cmd+B` | TipTap 粗体（编辑器内） |
| `Enter` | AI 输入框发送；`Shift+Enter` 换行 |

## 安全说明

- 安装版 API Key 不写入 SQLite、不写入前端 localStorage、不写入日志。
- 绿色版 API Key 使用 Windows DPAPI 加密后保存在 `data\api_key.bin`，不在 SQLite 或前端明文出现。
- AI 网络请求在 Rust 后端执行，前端只接收流式片段。
- Markdown 预览使用 DOMPurify 清洗。
- 当前版本不假设服务商支持 Function Calling、相同温度参数或相同流式格式；只依赖 Chat Completions 的最小公共子集。
- NSIS 安装器未做代码签名；正式分发前应配置签名证书，避免 SmartScreen 警告。

## 已知限制

- 本机开发沙箱下，WebView2 用户数据目录放在 `C:` 上创建失败，因此开发启动脚本使用 `D:\vscode\.promptfloat-webview2`；普通桌面环境默认使用 `%LOCALAPPDATA%` 即可。
- 绿色版的 API Key 使用 DPAPI，换 Windows 用户或换机器后无法解密，需要重新填写。
- 绿色版不支持开机启动。
- 天气依赖 Open-Meteo 的公共接口；离线或接口变更时会显示错误。
- 浅色主题和面板透明度设置尚未完整应用到界面层。
- 卸载/升级流程仍需手动验收。

## 项目结构

```text
PromptFloat/
├─ src/                  React 前端
│  ├─ panel/             面板、编辑器、AI、设置、工具箱
│  ├─ edge/              8px 边缘触发 UI
│  └─ lib/               Tauri 调用、Markdown、类型
├─ src-tauri/
│  ├─ src/               Rust 后端（窗口、DB、AI、工具、系统）
│  ├─ capabilities/      Tauri 权限
│  ├─ icons/             应用图标
│  └─ tauri.conf.json
├─ scripts/              MSVC / 图标 / 构建脚本 / mock AI
└─ docs/                 架构与截图
```

## GitHub

仓库：<https://github.com/qwelongh/PromptFloat>

源码已推送到 `main`。GitHub Actions 工作流位于 [`.github/workflows/windows-build.yml`](.github/workflows/windows-build.yml)，支持：

- 手动触发 Windows 构建；
- 推送 `v*` tag 时自动构建；
- 上传 NSIS 安装包和绿色版 ZIP 作为 Actions artifact。

克隆：

```powershell
git clone git@github.com:qwelongh/PromptFloat.git
cd PromptFloat
```

建议只把源码推到 Git，把 `target\`、`node_modules\`、安装包和绿色版 ZIP 作为 GitHub Release 附件上传，不要提交到仓库。

## 开发阶段

- [x] Phase 1：Tauri 2 + React + TS + Vite + Tailwind 骨架，实际编译
- [x] Phase 2：双窗口、边缘触发、多屏/DPI、动画、自动隐藏
- [x] Phase 3：TipTap、Markdown、SQLite 自动保存、文档切换
- [x] Phase 4：AI Provider、Windows 凭据、流式输出、Prompt 动作
- [x] Phase 5：日期、天气、文本工具、编程查询入口
- [x] Phase 6：托盘、开机启动、全局快捷键、设置、错误处理
- [x] Phase 7：Release 编译、NSIS 安装包、绿色版 ZIP
  - 安装/卸载的自动化验收受本机 SmartScreen 未签名弹窗影响，需要手动确认。

## 验收记录

| 项目 | 结果 |
|---|---|
| TypeScript + Vite 构建 | 通过 |
| Rust `cargo check` | 通过（无警告） |
| Release 编译 | 通过 |
| NSIS 安装包 | 已生成，3.77 MiB |
| 绿色版 ZIP | 已生成，约 5.0 MiB |
| 双窗口启动 | 通过 |
| 右侧边缘 8px 触发区 | 通过（窗口裁剪 region 为 8px） |
| 多显示器 | 通过（主屏右侧 + 副屏右侧各一个触发区） |
| 滑入/滑出动画 | 通过 |
| 鼠标离开自动隐藏 | 通过 |
| 全局快捷键 `Alt+Shift+P` | 通过 |
| 设置/工具箱 UI | 通过（UIA 实测打开设置、工具箱、日期时间、天气） |
| 开机启动 | 通过（打开/关闭后检查 Run 注册表项） |
| 天气 | 通过（Open-Meteo；修复了逗号被编码导致超时的问题） |
| AI 流式接口 | 通过（本地 mock SSE：Hello from PromptFloat mock stream.） |
| AI 真实服务商 | 需要用户配置真实 API Key 后验证 |
| 安装 | 已完成（当前用户安装到 D:\testfile\PromptFloat，托盘/快捷方式正常） |
| 绿色版数据隔离 | 通过（数据只写入程序目录 `data\`，AppData 时间戳未变化） |
| 卸载/升级 | 仍需手动验收 |

> 安装包未做代码签名。正式发布前建议使用受信任的代码签名证书，避免 SmartScreen 拦截。
