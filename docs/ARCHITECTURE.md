# PromptFloat 架构

## 1. 双窗口

### PromptPanel

- Tauri label：`panel`
- 无边框、置顶、不显示在任务栏（原生 `WS_EX_TOOLWINDOW`）
- 默认逻辑尺寸 650 × 500，可缩放
- 隐藏时使用 `window.hide()`，WebView 与 React 状态保留
- 关闭请求被拦截：隐藏到后台，不退出进程

### EdgeTrigger

- 每个显示器一个 Tauri window，label `edge-0`、`edge-1`…
- 物理宽度 = `triggerWidth × monitor.scaleFactor`
- 原生 `WS_POPUP`，避免 Windows 对普通窗口的 135px 最小宽度限制
- 不抢焦点（`set_focusable(false)`），不显示在任务栏
- 只负责视觉提示和 pointer enter；真正的边缘检测由 Rust 全局轮询完成

## 2. 边缘检测

`windows::tick` 每 55ms 执行一次：

1. `GetCursorPos` 获取物理光标坐标；
2. 根据光标所在显示器的工作区判断边缘；
3. 面板隐藏时：
   - 光标离右/左边缘 ≤ 触发宽度；
   - 不在“隐藏后等待离开边缘”的冷却状态；
   - 不在 420ms 隐藏冷却内；
   - → 展开。
4. 面板显示时：
   - 光标在面板矩形内 → 取消隐藏计时；
   - 面板外且未固定、未输入、未选择、未拖动 → 800ms 后隐藏。

### 为什么用原生轮询

`EdgeTrigger` WebView 在窗口不可交互、鼠标快速掠过、其他应用全屏时可能漏掉 `mouseenter`。全局 `GetCursorPos` 不依赖焦点和浏览器事件，在多显示器和置顶窗口场景更可靠。

### 工作区与 DPI

- 使用 `MonitorFromPoint` + `GetMonitorInfoW` 的 `rcWork`（已排除任务栏）。
- 面板尺寸/位置使用**物理像素**：
  - 逻辑宽度 650 → 物理 `650 × scale`；
  - 面板宽度/高度会 clamp 到工作区内。
- 边缘触发宽度同样按显示器 scale 缩放。
- 面板始终在光标所在显示器的 `rcWork` 内垂直居中。

## 3. 窗口状态机

`AppState`：

- `settings: RwLock<Settings>`
- `runtime: Mutex<RuntimeState>`：可见、动画、固定、拖动/输入截止时间、隐藏计时、边缘冷却
- `animation_generation: AtomicU64`：取消过时动画
- `db: Mutex<Option<Connection>>`
- `ai_request_id` / `ai_cancel`

所有窗口操作由 Rust 协调，前端只发送意图（pin/hide/save/interaction），不直接决定窗口状态。

### 死锁规避

Tauri 的窗口方法会调度到事件循环。`tick` 在持有 `RuntimeState` 锁时**不得**调用 `outer_position()`、`set_position()`、`available_monitors()` 等窗口/显示器 API。当前实现先读取窗口 bounds 和光标工作区，再进入锁；动画结束时只做状态更新，焦点/置顶调度到主线程。

### 动画

- 隐藏位置 = 工作区外侧（右：`work.right`；左：`work.left - width`）
- 显示位置 = 工作区内贴边
- ease-out cubic，16ms 帧
- 每个动画带 generation；新的 show/hide 会让旧动画在下一帧退出
- 动画期间 `animating = true`，屏蔽重复触发

## 4. 数据层

`rusqlite` bundled SQLite：

```sql
documents(id, title, content_json, content_text, markdown, created_at, updated_at)
settings(key, value)
prompts(id, name, content, created_at)
usage_records(id, kind, detail, created_at)
```

- 首次启动插入欢迎文档。
- 前端 520ms 防抖自动保存；隐藏/退出前显式 flush。
- `content_json` 当前保存 TipTap HTML；Markdown 单独保存，便于双模式切换。
- Settings 以 JSON 存于 `settings` 单行；API Key 不在其中。

## 5. AI

```text
React AiDock
  → invoke start_ai_chat
    → Rust reqwest POST {base}/chat/completions
      → SSE bytes → ai-chunk events
      → ai-done / ai-error
  ← listen(ai-chunk/ai-done/ai-error)
```

- Base URL 规范化：若以 `/chat/completions` 结尾则原样使用，否则追加。
- 只依赖 OpenAI 兼容最小字段：`model`、`messages`、`temperature`、`stream`。
- 不发送 tools / function calling 字段。
- API Key 从 Windows Credential Manager 读取，使用 `Authorization: Bearer`。
- 取消：`stop_ai_chat` 设置原子标记，下一个 chunk 检查后退出。
- 错误：HTTP 状态、API `error.message`、超时、网络错误均转为前端可读消息。

## 6. 安全边界

- 前端无法读取 API Key；`has_api_key` 只返回布尔值。
- `save_api_key` 只写入当前用户凭据；不落盘。
- Markdown 预览经过 DOMPurify。
- Tauri capability 只暴露自定义命令；未启用不必要的 shell/fs 插件权限。
- 后端不发日志包含 API Key。

## 7. 系统集成

- **托盘**：Open / Hide / Settings / Quit；设置通过 `open-settings` 事件通知前端。
- **全局快捷键**：`Alt+Shift+P`，注册失败只记录，不阻止启动。
- **开机启动**：`tauri-plugin-autostart`；设置页读取/切换。
- **单实例**：`tauri-plugin-single-instance`，第二次启动直接展开面板。
- **退出**：托盘 Quit 调用 `app.exit(0)`；面板关闭只隐藏。

## 8. 已知环境适配

本机 VS 2026 Build Tools 让 `cc-rs 1.14` 无法自动找到 MSVC/SDK include；`scripts/msvc-env.cmd` 显式注入：

- MSVC include
- Windows SDK ucrt/shared/um
- `CRATE_CC_NO_DEFAULTS=1`
- `CFLAGS` 使用 `/I...`（MSVC 不接受 `-I` 作为 include）

此外，DSH 开发沙箱下 WebView2 数据目录放在 C: 会失败，开发启动使用 `D:\vscode\.promptfloat-webview2`；普通桌面安装包默认使用 `%LOCALAPPDATA%\PromptFloat\WebView2`。