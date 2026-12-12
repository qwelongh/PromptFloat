import { useEffect, useState } from "react";
import { Check, KeyRound, Loader2, Moon, PanelLeft, PanelRight, PlugZap, Sun, X } from "lucide-react";
import { cn } from "../lib/cn";
import { call, errorMessage } from "../lib/tauri";
import type { Settings } from "../lib/types";

interface SettingsModalProps {
  open: boolean;
  settings: Settings;
  onClose: () => void;
  onSave: (settings: Settings) => Promise<void>;
}

type Tab = "window" | "ai" | "appearance" | "system";

const TABS: Array<{ id: Tab; label: string }> = [
  { id: "window", label: "窗口" },
  { id: "ai", label: "AI" },
  { id: "appearance", label: "外观" },
  { id: "system", label: "系统" },
];

function Field({ label, hint, children }: { label: string; hint?: string; children: React.ReactNode }) {
  return (
    <label className="settings-field">
      <span className="settings-label">{label}</span>
      {children}
      {hint && <span className="settings-hint">{hint}</span>}
    </label>
  );
}

function Toggle({
  checked,
  onChange,
  label,
}: {
  checked: boolean;
  onChange: (value: boolean) => void;
  label: string;
}) {
  return (
    <button
      type="button"
      className={cn("settings-toggle", checked && "is-on")}
      role="switch"
      aria-checked={checked}
      onClick={() => onChange(!checked)}
    >
      <span className="settings-toggle-knob" />
      <span>{label}</span>
    </button>
  );
}

export default function SettingsModal({ open, settings, onClose, onSave }: SettingsModalProps) {
  const [draft, setDraft] = useState(settings);
  const [tab, setTab] = useState<Tab>("window");
  const [saving, setSaving] = useState(false);
  const [apiKey, setApiKey] = useState("");
  const [hasKey, setHasKey] = useState(false);
  const [keyStatus, setKeyStatus] = useState("");
  const [testResult, setTestResult] = useState("");
  const [testing, setTesting] = useState(false);
  const [autostart, setAutostart] = useState(false);
  const [portable, setPortable] = useState(false);

  useEffect(() => {
    if (open) {
      setDraft(settings);
      setApiKey("");
      setTestResult("");
      setKeyStatus("");
      void call<boolean>("has_api_key")
        .then(setHasKey)
        .catch(() => setHasKey(false));
      void call<boolean>("is_portable")
        .then(setPortable)
        .catch(() => setPortable(false));
      void call<boolean>("get_autostart")
        .then(setAutostart)
        .catch(() => setAutostart(false));
    }
  }, [open, settings]);

  if (!open) return null;

  const patch = <K extends keyof Settings>(key: K, value: Settings[K]) => {
    setDraft((current) => ({ ...current, [key]: value }));
  };

  return (
    <div className="settings-backdrop" onPointerDown={onClose}>
      <div className="settings-modal" onPointerDown={(event) => event.stopPropagation()}>
        <header className="settings-head">
          <div>
            <div className="settings-eyebrow">PROMPTFLOAT</div>
            <h2>设置</h2>
          </div>
          <button type="button" className="settings-close" onClick={onClose} aria-label="关闭设置">
            <X size={16} />
          </button>
        </header>

        <div className="settings-layout">
          <nav className="settings-tabs">
            {TABS.map((item) => (
              <button
                type="button"
                key={item.id}
                className={cn("settings-tab", tab === item.id && "is-active")}
                onClick={() => setTab(item.id)}
              >
                {item.label}
              </button>
            ))}
          </nav>

          <div className="settings-content">
            {tab === "window" && (
              <>
                <div className="settings-section">
                  <div className="settings-section-title">停靠与尺寸</div>
                  <Field label="停靠方向">
                    <div className="settings-segment">
                      <button
                        type="button"
                        className={cn(draft.dockSide === "right" && "is-active")}
                        onClick={() => patch("dockSide", "right")}
                      >
                        <PanelRight size={13} /> 右侧
                      </button>
                      <button
                        type="button"
                        className={cn(draft.dockSide === "left" && "is-active")}
                        onClick={() => patch("dockSide", "left")}
                      >
                        <PanelLeft size={13} /> 左侧
                      </button>
                    </div>
                  </Field>
                  <div className="settings-grid-2">
                    <Field label="面板宽度 (px)">
                      <input
                        type="number"
                        min={420}
                        max={1400}
                        value={draft.panelWidth}
                        onChange={(event) => patch("panelWidth", Number(event.target.value))}
                      />
                    </Field>
                    <Field label="面板高度 (px)">
                      <input
                        type="number"
                        min={320}
                        max={1200}
                        value={draft.panelHeight}
                        onChange={(event) => patch("panelHeight", Number(event.target.value))}
                      />
                    </Field>
                  </div>
                  <div className="settings-grid-2">
                    <Field label="触发区宽度 (px)" hint="隐藏时保留在屏幕边缘">
                      <input
                        type="number"
                        min={4}
                        max={24}
                        value={draft.triggerWidth}
                        onChange={(event) => patch("triggerWidth", Number(event.target.value))}
                      />
                    </Field>
                    <Field label="动画时长 (ms)">
                      <input
                        type="number"
                        min={0}
                        max={1200}
                        step={10}
                        value={draft.animationMs}
                        onChange={(event) => patch("animationMs", Number(event.target.value))}
                      />
                    </Field>
                  </div>
                </div>

                <div className="settings-section">
                  <div className="settings-section-title">行为</div>
                  <Toggle
                    checked={draft.autoHide}
                    onChange={(value) => patch("autoHide", value)}
                    label="鼠标离开后自动隐藏"
                  />
                  <Field label="自动隐藏延迟 (ms)">
                    <input
                      type="number"
                      min={150}
                      max={10000}
                      step={50}
                      value={draft.autoHideDelayMs}
                      onChange={(event) => patch("autoHideDelayMs", Number(event.target.value))}
                    />
                  </Field>
                  <Toggle
                    checked={draft.alwaysOnTop}
                    onChange={(value) => patch("alwaysOnTop", value)}
                    label="面板置顶"
                  />
                  <Toggle
                    checked={draft.startHidden}
                    onChange={(value) => patch("startHidden", value)}
                    label="启动后隐藏到后台"
                  />
                </div>
              </>
            )}

            {tab === "ai" && (
              <div className="settings-placeholder">
                <div className="settings-section-title">AI 服务</div>
                <p>
                  使用 OpenAI 兼容的 Chat Completions 接口。API Key 只写入 Windows
                  凭据管理器，不进入 SQLite、日志或前端存储。
                </p>
                <Field label="Provider 名称">
                  <input value={draft.providerName} onChange={(event) => patch("providerName", event.target.value)} />
                </Field>
                <Field label="API Base URL">
                  <input
                    value={draft.apiBaseUrl}
                    onChange={(event) => patch("apiBaseUrl", event.target.value)}
                    placeholder="https://api.openai.com/v1"
                  />
                </Field>
                <Field label="模型名称">
                  <input
                    value={draft.modelName}
                    onChange={(event) => patch("modelName", event.target.value)}
                    placeholder="gpt-4o-mini"
                  />
                </Field>

                <Field
                  label="API Key"
                  hint={hasKey ? "已保存在 Windows 凭据管理器中；输入新值可覆盖。" : "当前未保存 API Key。"}
                >
                  <div className="settings-key-row">
                    <input
                      type="password"
                      value={apiKey}
                      onChange={(event) => setApiKey(event.target.value)}
                      placeholder={hasKey ? "••••••••••••••••" : "sk-..."}
                      autoComplete="off"
                    />
                    <button
                      type="button"
                      className="settings-inline-btn"
                      onClick={async () => {
                        if (!apiKey.trim()) return;
                        try {
                          await call("save_api_key", { apiKey });
                          setHasKey(true);
                          setApiKey("");
                          setKeyStatus("密钥已保存");
                        } catch (reason) {
                          setKeyStatus(errorMessage(reason));
                        }
                      }}
                    >
                      <KeyRound size={12} /> 保存
                    </button>
                    <button
                      type="button"
                      className="settings-inline-btn is-danger"
                      onClick={async () => {
                        try {
                          await call("delete_api_key");
                          setHasKey(false);
                          setKeyStatus("密钥已删除");
                        } catch (reason) {
                          setKeyStatus(errorMessage(reason));
                        }
                      }}
                    >
                      删除
                    </button>
                  </div>
                  {keyStatus && <span className="settings-key-status">{keyStatus}</span>}
                </Field>

                <div className="settings-grid-2">
                  <Field label="温度" hint="0 – 2，部分服务商可能忽略">
                    <input
                      type="number"
                      min={0}
                      max={2}
                      step={0.1}
                      value={draft.temperature}
                      onChange={(event) => patch("temperature", Number(event.target.value))}
                    />
                  </Field>
                  <div className="settings-test-box">
                    <button
                      type="button"
                      className="settings-test-btn"
                      disabled={testing}
                      onClick={async () => {
                        setTesting(true);
                        setTestResult("");
                        try {
                          const result = await call<string>("test_ai_connection", {
                            baseUrl: draft.apiBaseUrl,
                            model: draft.modelName,
                            apiKey: apiKey.trim() ? apiKey : null,
                          });
                          setTestResult(result);
                        } catch (reason) {
                          setTestResult(errorMessage(reason));
                        } finally {
                          setTesting(false);
                        }
                      }}
                    >
                      {testing ? <Loader2 size={12} className="spin" /> : <PlugZap size={12} />}
                      {testing ? "测试中…" : "测试连接"}
                    </button>
                  </div>
                </div>

                <Toggle
                  checked={draft.stream}
                  onChange={(value) => patch("stream", value)}
                  label="启用流式输出"
                />
                {testResult && <div className="settings-test-result">{testResult}</div>}
              </div>
            )}

            {tab === "appearance" && (
              <div className="settings-placeholder">
                <div className="settings-section-title">主题</div>
                <div className="settings-segment">
                  <button type="button" className={cn(draft.theme === "dark" && "is-active")} onClick={() => patch("theme", "dark")}>
                    <Moon size={13} /> 深色
                  </button>
                  <button type="button" className={cn(draft.theme === "light" && "is-active")} onClick={() => patch("theme", "light")}>
                    <Sun size={13} /> 浅色
                  </button>
                  <button type="button" className={cn(draft.theme === "system" && "is-active")} onClick={() => patch("theme", "system")}>
                    跟随系统
                  </button>
                </div>
                <Field label="面板不透明度" hint="0.55 – 1.0">
                  <input
                    type="range"
                    min={0.55}
                    max={1}
                    step={0.01}
                    value={draft.panelOpacity}
                    onChange={(event) => patch("panelOpacity", Number(event.target.value))}
                  />
                </Field>
              </div>
            )}

            {tab === "system" && (
              <div className="settings-placeholder">
                <div className="settings-section-title">系统集成</div>
                <p>
                  系统托盘、开机启动和全局快捷键将在 Phase 6 完成。当前版本已经具备双窗口、
                  贴边检测和自动隐藏基础。
                </p>
                {portable ? (
                  <div className="settings-hint" style={{ marginBottom: 9 }}>
                    绿色版不写入注册表，因此不支持开机启动。
                  </div>
                ) : (
                  <Toggle
                    checked={autostart}
                    onChange={async (value) => {
                      setAutostart(value);
                      patch("launchAtStartup", value);
                      try {
                        await call("set_autostart", { enabled: value });
                      } catch {
                        setAutostart(!value);
                        patch("launchAtStartup", !value);
                      }
                    }}
                    label="开机启动"
                  />
                )}
                <Field label="默认城市">
                  <input value={draft.defaultCity} onChange={(event) => patch("defaultCity", event.target.value)} />
                </Field>
                <Field label="全局快捷键">
                  <input value={draft.globalShortcut} onChange={(event) => patch("globalShortcut", event.target.value)} />
                </Field>
              </div>
            )}
          </div>
        </div>

        <footer className="settings-footer">
          <span className="settings-footer-note">配置仅保存在本机</span>
          <div className="settings-footer-actions">
            <button type="button" className="settings-btn" onClick={onClose}>
              取消
            </button>
            <button
              type="button"
              className="settings-btn is-primary"
              disabled={saving}
              onClick={async () => {
                setSaving(true);
                try {
                  if (apiKey.trim()) {
                    await call("save_api_key", { apiKey });
                    setHasKey(true);
                  }
                  await onSave(draft);
                  onClose();
                } finally {
                  setSaving(false);
                }
              }}
            >
              <Check size={14} /> {saving ? "保存中…" : "保存设置"}
            </button>
          </div>
        </footer>
      </div>
    </div>
  );
}