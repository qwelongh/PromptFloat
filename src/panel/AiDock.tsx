import { useCallback, useEffect, useRef, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import {
  ChevronDown,
  ChevronUp,
  Clipboard,
  CornerDownLeft,
  FilePlus2,
  Replace,
  Send,
  Sparkles,
  Square,
  Wand2,
} from "lucide-react";
import { cn } from "../lib/cn";
import { call, errorMessage } from "../lib/tauri";
import type { Settings } from "../lib/types";

interface AiDockProps {
  settings: Settings | null;
  selectedText: string;
  onInteraction: (kind: "typing" | "selecting") => void;
  onInsert: (text: string) => void;
  onReplace: (text: string) => void;
  onNewDocument: (text: string) => void;
}

interface ChatEntry {
  id: string;
  role: "user" | "assistant" | "system";
  content: string;
  pending?: boolean;
}

interface ChunkPayload {
  requestId: number;
  delta: string;
}

interface DonePayload {
  requestId: number;
  content: string;
}

interface ErrorPayload {
  requestId: number;
  message: string;
}

const TASKS: Array<{ id: string; label: string; system: string }> = [
  {
    id: "optimize",
    label: "优化 Prompt",
    system:
      "你是一名资深 Prompt 工程师。请优化用户提供的 Prompt：保留意图，补足上下文、约束和输出格式。只输出优化后的 Prompt 本身，不要解释。",
  },
  {
    id: "expand",
    label: "扩写",
    system:
      "请把用户提供的 Prompt 或文本扩写得更完整：补充背景、目标、约束和期望输出。保持原意，结构清晰，只输出结果。",
  },
  {
    id: "shorten",
    label: "精简",
    system:
      "请把用户提供的 Prompt 或文本精简到最短但仍保留关键信息。只输出精简后的内容，不要解释。",
  },
  {
    id: "polish",
    label: "润色",
    system:
      "请润色用户提供的文本：保持原意和事实，改善表达、节奏和清晰度。只输出润色后的文本。",
  },
  {
    id: "explain",
    label: "解释代码",
    system:
      "你是一名资深软件工程师。请解释用户提供的代码：目的、关键流程、参数、返回值、复杂度与潜在问题。使用简洁的中文。",
  },
  {
    id: "generate",
    label: "生成代码",
    system:
      "你是一名资深软件工程师。根据用户需求生成可直接运行的代码，先给代码块，再用少量文字说明关键点和依赖。",
  },
];

const SYSTEM_CHAT =
  "你是 PromptFloat 的 AI 助手，一个轻量、直接、可靠的桌面工作台助手。回答简洁、准确，使用中文；代码使用 Markdown 代码块。";

function uid(): string {
  return `${Date.now()}-${Math.random().toString(16).slice(2)}`;
}

export default function AiDock({
  settings,
  selectedText,
  onInteraction,
  onInsert,
  onReplace,
  onNewDocument,
}: AiDockProps) {
  const [open, setOpen] = useState(false);
  const [draft, setDraft] = useState("");
  const [messages, setMessages] = useState<ChatEntry[]>([]);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");
  const requestRef = useRef(0);
  const assistantRef = useRef<string | null>(null);
  const endRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (endRef.current) endRef.current.scrollIntoView({ block: "end" });
  }, [messages, open]);

  useEffect(() => {
    const openDock = () => setOpen(true);
    window.addEventListener("pf-open-ai", openDock);
    return () => window.removeEventListener("pf-open-ai", openDock);
  }, []);

  useEffect(() => {
    let alive = true;
    const subs = Promise.all([
      listen<ChunkPayload>("ai-chunk", (event) => {
        if (!alive || event.payload.requestId !== requestRef.current) return;
        const id = assistantRef.current;
        if (!id) return;
        setMessages((current) =>
          current.map((entry) =>
            entry.id === id ? { ...entry, content: entry.content + event.payload.delta } : entry,
          ),
        );
      }),
      listen<DonePayload>("ai-done", (event) => {
        if (!alive || event.payload.requestId !== requestRef.current) return;
        setBusy(false);
        const id = assistantRef.current;
        if (!id) return;
        setMessages((current) =>
          current.map((entry) =>
            entry.id === id
              ? {
                  ...entry,
                  content: event.payload.content || entry.content || "（空响应）",
                  pending: false,
                }
              : entry,
          ),
        );
        assistantRef.current = null;
      }),
      listen<ErrorPayload>("ai-error", (event) => {
        if (!alive || event.payload.requestId !== requestRef.current) return;
        setBusy(false);
        const id = assistantRef.current;
        if (id) {
          setMessages((current) =>
            current.map((entry) =>
              entry.id === id
                ? { ...entry, content: `请求失败：${event.payload.message}`, pending: false }
                : entry,
            ),
          );
        } else {
          setError(event.payload.message);
        }
        assistantRef.current = null;
      }),
    ]);

    return () => {
      alive = false;
      void subs.then((unlisteners) => unlisteners.forEach((unlisten) => unlisten()));
    };
  }, []);

  const sendRequest = useCallback(
    async (system: string, userContent: string, displayContent: string) => {
      if (busy) return;
      if (!settings) {
        setError("设置尚未加载");
        return;
      }
      if (!userContent.trim()) {
        setError("请输入内容或先选中文本");
        return;
      }
      setError("");
      const requestId = Date.now();
      requestRef.current = requestId;
      const userId = uid();
      const assistantId = uid();
      assistantRef.current = assistantId;

      setMessages((current) => [
        ...current,
        { id: userId, role: "user", content: displayContent },
        { id: assistantId, role: "assistant", content: "", pending: true },
      ]);
      setBusy(true);

      const history = messages
        .filter((entry) => entry.role !== "system" && entry.content)
        .slice(-8)
        .map((entry) => ({ role: entry.role, content: entry.content }));

      try {
        await call<number>("start_ai_chat", {
          request: {
            requestId,
            system,
            messages: [...history, { role: "user", content: userContent }],
            temperature: settings.temperature,
          },
        });
      } catch (reason) {
        setBusy(false);
        const message = errorMessage(reason);
        setError(message);
        setMessages((current) =>
          current.map((entry) =>
            entry.id === assistantId
              ? { ...entry, content: `请求失败：${message}`, pending: false }
              : entry,
          ),
        );
        assistantRef.current = null;
      }
    },
    [busy, messages, settings],
  );

  useEffect(() => {
    const handler = (event: Event) => {
      const detail = (event as CustomEvent<{ system: string; content: string; label: string }>).detail;
      if (!detail?.content?.trim()) return;
      setOpen(true);
      void sendRequest(detail.system, detail.content, detail.label || "工具查询");
    };
    window.addEventListener("pf-ai-task", handler);
    return () => window.removeEventListener("pf-ai-task", handler);
  }, [sendRequest]);

  const send = () => {
    const text = draft.trim();
    if (!text) return;
    const selection = selectedText.trim();
    const content = selection
      ? `选中的文本：\n${selection}\n\n我的要求：\n${text}`
      : text;
    const display = selection ? `【选中文本】${text}` : text;
    setDraft("");
    void sendRequest(SYSTEM_CHAT, content, display);
    onInteraction("typing");
  };

  const runTask = (task: (typeof TASKS)[number]) => {
    const source = selectedText.trim() || draft.trim();
    if (!source) {
      setError("请先选中文本，或在输入框里输入内容");
      return;
    }
    setDraft("");
    void sendRequest(task.system, source, `【${task.label}】\n${source.slice(0, 180)}`);
    onInteraction("typing");
  };

  const stop = () => {
    void call("stop_ai_chat").catch(() => undefined);
    setBusy(false);
    const id = assistantRef.current;
    if (id) {
      setMessages((current) =>
        current.map((entry) =>
          entry.id === id ? { ...entry, content: `${entry.content}\n\n（已停止）`, pending: false } : entry,
        ),
      );
    }
    assistantRef.current = null;
  };

  const model = settings?.modelName || "未配置模型";
  const latestAssistant = [...messages].reverse().find((entry) => entry.role === "assistant" && !entry.pending);

  return (
    <section className={cn("ai-dock", open && "is-open")}>
      <button
        type="button"
        className="ai-dock-head"
        onClick={() => {
          setOpen((value) => !value);
          onInteraction("typing");
        }}
        aria-expanded={open}
      >
        <span className="ai-dock-title">
          <span className="ai-orb">
            <Sparkles size={12} />
          </span>
          AI 助手
          <span className="ai-dock-badge">{settings?.stream ? "流式" : "普通"}</span>
        </span>
        <span className="ai-dock-head-right">
          <span className="ai-dock-hint">{model}</span>
          {open ? <ChevronDown size={14} /> : <ChevronUp size={14} />}
        </span>
      </button>

      {open && (
        <div className="ai-dock-body">
          <div className="ai-action-row">
            {TASKS.map((task) => (
              <button
                type="button"
                key={task.id}
                className="ai-action-chip"
                onClick={() => runTask(task)}
                title={selectedText ? "使用选中的文本" : "需要先选中文本或输入内容"}
              >
                {task.id === "optimize" && <Wand2 size={12} />}
                {task.label}
              </button>
            ))}
          </div>

          <div className="ai-transcript">
            {messages.length === 0 ? (
              <div className="ai-empty">
                <Sparkles size={16} />
                <p>把 Prompt 或代码放进对话，AI 会以流式返回结果。</p>
                <span>{selectedText ? `已选中 ${selectedText.length} 个字符` : "选中文本后可直接优化、扩写、润色"}</span>
              </div>
            ) : (
              messages.map((message) => (
                <div key={message.id} className={cn("ai-message", `is-${message.role}`)}>
                  <div className="ai-message-role">
                    {message.role === "user" ? "你" : message.role === "assistant" ? "AI" : "系统"}
                    {message.pending && <span className="ai-typing">生成中</span>}
                  </div>
                  <div className="ai-message-content">{message.content || (message.pending ? "…" : "")}</div>
                  {message.role === "assistant" && message === latestAssistant && (
                    <div className="ai-message-actions">
                      <button type="button" title="复制结果" onClick={() => void navigator.clipboard.writeText(message.content)}>
                        <Clipboard size={12} /> 复制
                      </button>
                      <button type="button" title="替换选中文字" onClick={() => onReplace(message.content)}>
                        <Replace size={12} /> 替换
                      </button>
                      <button type="button" title="插入当前文档" onClick={() => onInsert(message.content)}>
                        <CornerDownLeft size={12} /> 插入
                      </button>
                      <button type="button" title="新建文档保存" onClick={() => onNewDocument(message.content)}>
                        <FilePlus2 size={12} /> 新建
                      </button>
                    </div>
                  )}
                </div>
              ))
            )}
            <div ref={endRef} />
          </div>

          <div className="ai-composer">
            {error && <div className="ai-composer-error">{error}</div>}
            <textarea
              value={draft}
              onChange={(event) => {
                setDraft(event.target.value);
                onInteraction("typing");
              }}
              placeholder={selectedText ? "已选中文本，输入要求后发送…" : "问点什么，或先选中文本…"}
              rows={2}
              onKeyDown={(event) => {
                if (event.key === "Enter" && !event.shiftKey) {
                  event.preventDefault();
                  send();
                }
              }}
            />
            <div className="ai-composer-actions">
              <span className="ai-composer-note">
                {selectedText ? `已选 ${selectedText.length} 字` : "Enter 发送 · Shift+Enter 换行"}
              </span>
              <div className="ai-composer-buttons">
                {busy && (
                  <button type="button" className="ai-stop" onClick={stop}>
                    <Square size={12} /> 停止
                  </button>
                )}
                <button type="button" className="ai-send" onClick={send} disabled={!draft.trim() || busy}>
                  <Send size={13} /> 发送
                </button>
              </div>
            </div>
          </div>
        </div>
      )}
    </section>
  );
}