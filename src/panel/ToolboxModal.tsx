import { useCallback, useEffect, useMemo, useState } from "react";
import {
  Braces,
  Clock3,
  CloudSun,
  Code2,
  Copy,
  Loader2,
  MapPin,
  Sparkles,
  Wrench,
  X,
} from "lucide-react";
import { cn } from "../lib/cn";
import { call, errorMessage } from "../lib/tauri";
import { markdownToHtml } from "../lib/markdown";
import type { TimeInfo, WeatherNow } from "../lib/types";

interface ToolboxModalProps {
  open: boolean;
  defaultCity: string;
  onClose: () => void;
}

type Tab = "time" | "weather" | "text" | "code";

const TABS: Array<{ id: Tab; label: string; icon: typeof Clock3 }> = [
  { id: "time", label: "日期时间", icon: Clock3 },
  { id: "weather", label: "天气", icon: CloudSun },
  { id: "text", label: "文本工具", icon: Braces },
  { id: "code", label: "编程查询", icon: Code2 },
];

function formatClock(date: Date): string {
  return date.toLocaleTimeString("zh-CN", { hour12: false });
}

export default function ToolboxModal({ open, defaultCity, onClose }: ToolboxModalProps) {
  const [tab, setTab] = useState<Tab>("time");
  const [clock, setClock] = useState(new Date());
  const [timeInfo, setTimeInfo] = useState<TimeInfo | null>(null);
  const [city, setCity] = useState(defaultCity);
  const [weather, setWeather] = useState<WeatherNow | null>(null);
  const [weatherError, setWeatherError] = useState("");
  const [weatherLoading, setWeatherLoading] = useState(false);
  const [text, setText] = useState("");
  const [textNotice, setTextNotice] = useState("");
  const [code, setCode] = useState("");
  const [codeQuery, setCodeQuery] = useState("");

  useEffect(() => {
    if (!open) return;
    setCity(defaultCity);
    void call<TimeInfo>("get_time_info").then(setTimeInfo).catch(() => undefined);
  }, [open, defaultCity]);

  useEffect(() => {
    if (!open) return;
    const timer = window.setInterval(() => setClock(new Date()), 1000);
    return () => window.clearInterval(timer);
  }, [open]);

  const loadWeather = useCallback(async () => {
    if (!city.trim()) return;
    setWeatherLoading(true);
    setWeatherError("");
    try {
      const result = await call<WeatherNow>("get_weather", { city });
      setWeather(result);
    } catch (reason) {
      setWeather(null);
      setWeatherError(errorMessage(reason));
    } finally {
      setWeatherLoading(false);
    }
  }, [city]);

  useEffect(() => {
    if (open && tab === "weather" && city.trim() && !weather) {
      void loadWeather();
    }
  }, [open, tab, city, weather, loadWeather]);

  const preview = useMemo(() => (text.trim() ? markdownToHtml(text) : ""), [text]);

  const notifyText = (message: string) => {
    setTextNotice(message);
    window.setTimeout(() => setTextNotice(""), 1500);
  };

  const runJson = (pretty: boolean) => {
    try {
      const parsed = JSON.parse(text);
      setText(JSON.stringify(parsed, null, pretty ? 2 : 0));
      notifyText(pretty ? "JSON 已格式化" : "JSON 已压缩");
    } catch (error) {
      notifyText(`JSON 解析失败：${(error as Error).message}`);
    }
  };

  const askAi = (system: string, label: string) => {
    const content = code.trim() || codeQuery.trim();
    if (!content) return;
    const detail = { system, content, label };
    window.dispatchEvent(new CustomEvent("pf-ai-task", { detail }));
    onClose();
  };

  if (!open) return null;

  return (
    <div className="toolbox-backdrop" onPointerDown={onClose}>
      <div className="toolbox-modal" onPointerDown={(event) => event.stopPropagation()}>
        <header className="toolbox-head">
          <div>
            <div className="toolbox-eyebrow">
              <Wrench size={10} /> QUICK TOOLS
            </div>
            <h2>工具箱</h2>
          </div>
          <button type="button" className="settings-close" onClick={onClose} aria-label="关闭工具箱">
            <X size={16} />
          </button>
        </header>

        <div className="toolbox-tabs">
          {TABS.map((item) => {
            const Icon = item.icon;
            return (
              <button
                type="button"
                key={item.id}
                className={cn("toolbox-tab", tab === item.id && "is-active")}
                onClick={() => setTab(item.id)}
              >
                <Icon size={13} /> {item.label}
              </button>
            );
          })}
        </div>

        <div className="toolbox-body">
          {tab === "time" && (
            <div className="tool-time">
              <div className="tool-time-clock">{formatClock(clock)}</div>
              <div className="tool-time-date">
                {clock.toLocaleDateString("zh-CN", {
                  year: "numeric",
                  month: "long",
                  day: "numeric",
                  weekday: "long",
                })}
              </div>
              <div className="tool-time-grid">
                <span>本地时区</span>
                <strong>{timeInfo?.timezone ?? Intl.DateTimeFormat().resolvedOptions().timeZone}</strong>
                <span>ISO</span>
                <strong>{timeInfo?.iso ?? clock.toISOString()}</strong>
                <span>时间戳</span>
                <strong>{timeInfo?.timestamp ?? Math.floor(clock.getTime() / 1000)}</strong>
              </div>
              <p className="tool-note">直接读取 Windows 系统本地时间，不经过 AI。</p>
            </div>
          )}

          {tab === "weather" && (
            <div className="tool-weather">
              <div className="tool-weather-search">
                <MapPin size={13} />
                <input
                  value={city}
                  onChange={(event) => setCity(event.target.value)}
                  onKeyDown={(event) => {
                    if (event.key === "Enter") void loadWeather();
                  }}
                  placeholder="输入城市，例如：北京"
                />
                <button type="button" onClick={() => void loadWeather()} disabled={weatherLoading}>
                  {weatherLoading ? <Loader2 size={13} className="spin" /> : "查询"}
                </button>
              </div>

              {weatherError && <div className="tool-error">{weatherError}</div>}
              {weatherLoading && <div className="tool-loading">正在查询天气…</div>}
              {weather && !weatherLoading && (
                <div className="weather-card">
                  <div className="weather-main">
                    <div>
                      <div className="weather-city">
                        {weather.city}
                        {weather.country ? ` · ${weather.country}` : ""}
                      </div>
                      <div className="weather-desc">{weather.description}</div>
                    </div>
                    <div className="weather-temp">{Math.round(weather.temperature)}°</div>
                  </div>
                  <div className="weather-metrics">
                    <div>
                      <span>体感</span>
                      <strong>{Math.round(weather.apparentTemperature)}°C</strong>
                    </div>
                    <div>
                      <span>湿度</span>
                      <strong>{Math.round(weather.humidity)}%</strong>
                    </div>
                    <div>
                      <span>风速</span>
                      <strong>{weather.windSpeed.toFixed(1)} km/h</strong>
                    </div>
                  </div>
                  <div className="weather-foot">Open-Meteo · {weather.updatedAt} 更新</div>
                </div>
              )}
              <p className="tool-note">天气来自 Open-Meteo；查询失败时不会让 AI 编造实时天气。</p>
            </div>
          )}

          {tab === "text" && (
            <div className="tool-text">
              <div className="tool-text-grid">
                <div className="tool-text-panel">
                  <textarea
                    value={text}
                    onChange={(event) => setText(event.target.value)}
                    placeholder="粘贴 JSON、Markdown 或普通文本…"
                    spellCheck={false}
                  />
                  <div className="tool-text-actions">
                    <button type="button" onClick={() => runJson(true)}>JSON 格式化</button>
                    <button type="button" onClick={() => runJson(false)}>JSON 压缩</button>
                    <button type="button" onClick={() => setText([...new Set(text.split(/\r?\n/))].join("\n"))}>
                      去重
                    </button>
                    <button type="button" onClick={() => setText(text.replace(/[ \t]+/g, " ").replace(/\n{3,}/g, "\n\n").trim())}>
                      清理空白
                    </button>
                    <button type="button" onClick={() => setText(text.toUpperCase())}>大写</button>
                    <button type="button" onClick={() => setText(text.toLowerCase())}>小写</button>
                    <button
                      type="button"
                      onClick={() => {
                        void navigator.clipboard.writeText(text);
                        notifyText("已复制");
                      }}
                    >
                      <Copy size={11} /> 复制
                    </button>
                  </div>
                  {textNotice && <div className="tool-inline-notice">{textNotice}</div>}
                </div>
                <div className="tool-preview">
                  <div className="tool-preview-label">Markdown 预览</div>
                  <div
                    className="tool-preview-content"
                    dangerouslySetInnerHTML={{ __html: preview || "<p class='tool-preview-empty'>预览区域</p>" }}
                  />
                </div>
              </div>
            </div>
          )}

          {tab === "code" && (
            <div className="tool-code">
              <textarea
                value={code}
                onChange={(event) => setCode(event.target.value)}
                placeholder="粘贴函数、代码片段，或输入你想查询的内容…"
                spellCheck={false}
              />
              <input
                className="tool-code-query"
                value={codeQuery}
                onChange={(event) => setCodeQuery(event.target.value)}
                placeholder="可选：例如“这个函数在 Rust 里怎么用？”"
              />
              <div className="tool-code-actions">
                <button
                  type="button"
                  onClick={() =>
                    askAi(
                      "你是一名资深软件工程师。请解释用户提供的代码：用途、参数、返回值、关键流程与潜在问题。使用简洁的中文。",
                      "解释代码",
                    )
                  }
                >
                  <Sparkles size={12} /> 解释代码
                </button>
                <button
                  type="button"
                  onClick={() =>
                    askAi(
                      "请列出用户提供函数的参数、类型、含义、默认值和返回值，并指出调用时容易犯的错误。",
                      "查询函数参数",
                    )
                  }
                >
                  查询参数
                </button>
                <button
                  type="button"
                  onClick={() =>
                    askAi(
                      "请根据用户提供的函数或需求，给出一个最小可运行的调用示例，并说明依赖。只输出代码和必要说明。",
                      "生成示例",
                    )
                  }
                >
                  生成示例
                </button>
              </div>
              <p className="tool-note">
                编程查询通过底部 AI 助手处理，结果可插入编辑器。不会假设所有服务商都支持 Function Calling。
              </p>
            </div>
          )}
        </div>
      </div>
    </div>
  );
}