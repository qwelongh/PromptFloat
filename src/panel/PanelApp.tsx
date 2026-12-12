import { useCallback, useEffect, useRef, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { call, errorMessage } from "../lib/tauri";
import { markdownToHtml } from "../lib/markdown";
import type { DocumentRecord, DocumentSummary, Settings, WindowSnapshot } from "../lib/types";
import Toolbar from "./Toolbar";
import EditorPane, { type EditorPaneHandle } from "./EditorPane";
import AiDock from "./AiDock";
import SettingsModal from "./SettingsModal";
import DocumentDrawer from "./DocumentDrawer";
import ToolboxModal from "./ToolboxModal";

type SavePayload = {
  contentJson: string;
  contentText: string;
  markdown: string;
};

export default function PanelApp() {
  const [settings, setSettings] = useState<Settings | null>(null);
  const [windowState, setWindowState] = useState<WindowSnapshot | null>(null);
  const [documents, setDocuments] = useState<DocumentSummary[]>([]);
  const [active, setActive] = useState<DocumentRecord | null>(null);
  const [title, setTitle] = useState("");
  const [saveLabel, setSaveLabel] = useState("已保存");
  const [settingsOpen, setSettingsOpen] = useState(false);
  const [drawerOpen, setDrawerOpen] = useState(false);
  const [toolboxOpen, setToolboxOpen] = useState(false);
  const [toast, setToast] = useState("");
  const [error, setError] = useState("");
  const [loading, setLoading] = useState(true);
  const [selectedText, setSelectedText] = useState("");

  const editorRef = useRef<EditorPaneHandle | null>(null);
  const activeRef = useRef<DocumentRecord | null>(null);
  const titleRef = useRef("");
  const pendingRef = useRef<SavePayload | null>(null);
  const saveTimer = useRef<number | null>(null);
  const toastTimer = useRef<number | null>(null);
  const lastInteraction = useRef(0);
  const savingRef = useRef(false);

  const notify = useCallback((message: string) => {
    setToast(message);
    if (toastTimer.current) window.clearTimeout(toastTimer.current);
    toastTimer.current = window.setTimeout(() => setToast(""), 1600);
  }, []);

  const interaction = useCallback((kind: "typing" | "selecting" | "dragging_start" | "dragging_end") => {
    const now = Date.now();
    if ((kind === "typing" || kind === "selecting") && now - lastInteraction.current < 220) return;
    lastInteraction.current = now;
    void call("set_interaction", { kind }).catch(() => undefined);
  }, []);

  const refreshDocuments = useCallback(async () => {
    const list = await call<DocumentSummary[]>("list_documents");
    setDocuments(list);
    return list;
  }, []);

  const applyDocument = useCallback((document: DocumentRecord) => {
    setActive(document);
    activeRef.current = document;
    setTitle(document.title);
    titleRef.current = document.title;
    pendingRef.current = null;
    setSaveLabel("已保存");
    setSelectedText("");
  }, []);

  const loadDocument = useCallback(async (id: string) => {
    const document = await call<DocumentRecord | null>("get_document", { id });
    if (!document) return;
    applyDocument(document);
    setDrawerOpen(false);
  }, [applyDocument]);

  const persistNow = useCallback(async () => {
    const document = activeRef.current;
    if (!document || savingRef.current) return;
    const payload = pendingRef.current;
    if (!payload && titleRef.current === document.title) return;

    const data: SavePayload = payload ?? {
      contentJson: document.contentJson,
      contentText: document.contentText,
      markdown: document.markdown,
    };
    savingRef.current = true;
    setSaveLabel("保存中…");
    try {
      await call("save_document", {
        id: document.id,
        title: titleRef.current || "未命名文档",
        contentJson: data.contentJson,
        contentText: data.contentText,
        markdown: data.markdown,
      });
      pendingRef.current = null;
      setSaveLabel("已保存");
      await refreshDocuments();
    } catch (reason) {
      setSaveLabel("保存失败");
      setError(errorMessage(reason));
    } finally {
      savingRef.current = false;
    }
  }, [refreshDocuments]);

  const scheduleSave = useCallback(() => {
    setSaveLabel("未保存");
    if (saveTimer.current) window.clearTimeout(saveTimer.current);
    saveTimer.current = window.setTimeout(() => {
      void persistNow();
    }, 520);
  }, [persistNow]);

  useEffect(() => {
    let alive = true;
    (async () => {
      try {
        const [nextSettings, nextWindow] = await Promise.all([
          call<Settings>("get_settings"),
          call<WindowSnapshot>("get_window_state"),
        ]);
        if (!alive) return;
        setSettings(nextSettings);
        setWindowState(nextWindow);

        let list = await call<DocumentSummary[]>("list_documents");
        if (list.length === 0) {
          await call<DocumentRecord>("create_document", { title: "欢迎使用 PromptFloat" });
          list = await call<DocumentSummary[]>("list_documents");
        }
        if (!alive) return;
        setDocuments(list);
        if (list[0]) {
          const document = await call<DocumentRecord | null>("get_document", { id: list[0].id });
          if (document && alive) applyDocument(document);
        }
        setLoading(false);
        void call("panel_ready").catch(() => undefined);
      } catch (reason) {
        if (!alive) return;
        setError(errorMessage(reason));
        setLoading(false);
        void call("panel_ready").catch(() => undefined);
      }
    })();

    const unlistenPromise = listen<WindowSnapshot>("panel-state", (event) => {
      setWindowState(event.payload);
    });
    const unlistenSettings = listen("open-settings", () => setSettingsOpen(true));

    const onBeforeUnload = () => {
      void persistNow();
    };
    window.addEventListener("beforeunload", onBeforeUnload);

    return () => {
      alive = false;
      window.removeEventListener("beforeunload", onBeforeUnload);
      void unlistenPromise.then((unlisten) => unlisten());
      void unlistenSettings.then((unlisten) => unlisten());
    };
  }, [applyDocument, persistNow]);

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.ctrlKey && event.key.toLowerCase() === "k") {
        event.preventDefault();
        setToolboxOpen((value) => !value);
        return;
      }
      if (event.ctrlKey && event.key === ",") {
        event.preventDefault();
        setSettingsOpen(true);
        return;
      }
      if (event.ctrlKey && event.key.toLowerCase() === "j") {
        event.preventDefault();
        window.dispatchEvent(new Event("pf-open-ai"));
        return;
      }
      if (event.key !== "Escape") return;
      if (settingsOpen) {
        setSettingsOpen(false);
        return;
      }
      if (drawerOpen) {
        setDrawerOpen(false);
        return;
      }
      event.preventDefault();
      void (async () => {
        await persistNow();
        await call("hide_panel", { force: true }).catch(() => undefined);
      })();
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [drawerOpen, persistNow, settingsOpen]);

  useEffect(() => {
    const onPointerUp = () => interaction("dragging_end");
    window.addEventListener("pointerup", onPointerUp);
    window.addEventListener("pointercancel", onPointerUp);
    return () => {
      window.removeEventListener("pointerup", onPointerUp);
      window.removeEventListener("pointercancel", onPointerUp);
    };
  }, [interaction]);

  const queueContent = useCallback(
    (payload: SavePayload) => {
      const current = activeRef.current;
      if (!current) return;
      const next = {
        ...current,
        contentJson: payload.contentJson,
        contentText: payload.contentText,
        markdown: payload.markdown,
      };
      activeRef.current = next;
      setActive(next);
      pendingRef.current = payload;
      scheduleSave();
    },
    [scheduleSave],
  );

  const changeTitle = useCallback(
    (nextTitle: string) => {
      setTitle(nextTitle);
      titleRef.current = nextTitle;
      const current = activeRef.current;
      if (current) {
        const next = { ...current, title: nextTitle };
        activeRef.current = next;
        setActive(next);
      }
      scheduleSave();
    },
    [scheduleSave],
  );

  const copyText = useCallback(
    async (text?: string) => {
      const value = text?.trim() ? text : (activeRef.current?.contentText ?? "");
      if (!value.trim()) {
        notify("当前没有可复制的文字");
        return;
      }
      try {
        await navigator.clipboard.writeText(value);
        notify("已复制到剪贴板");
      } catch {
        notify("复制失败，请手动选择文本");
      }
    },
    [notify],
  );

  const togglePin = useCallback(async () => {
    const next = !(windowState?.pinned ?? false);
    setWindowState((current) => (current ? { ...current, pinned: next } : current));
    try {
      await call("set_pinned", { pinned: next });
      notify(next ? "已固定展开" : "已取消固定");
    } catch (reason) {
      setError(errorMessage(reason));
      setWindowState((current) => (current ? { ...current, pinned: !next } : current));
    }
  }, [notify, windowState?.pinned]);

  const createDocument = useCallback(async () => {
    await persistNow();
    try {
      const document = await call<DocumentRecord>("create_document", { title: "未命名文档" });
      applyDocument(document);
      await refreshDocuments();
      setDrawerOpen(false);
      notify("已新建文档");
    } catch (reason) {
      setError(errorMessage(reason));
    }
  }, [applyDocument, notify, persistNow, refreshDocuments]);

  const deleteDocument = useCallback(
    async (id: string) => {
      if (!window.confirm("删除这篇本地文档？此操作不可撤销。")) return;
      try {
        await call("delete_document", { id });
        let list = await refreshDocuments();
        if (list.length === 0) {
          const created = await call<DocumentRecord>("create_document", { title: "未命名文档" });
          list = await refreshDocuments();
          applyDocument(created);
        } else if (activeRef.current?.id === id) {
          const document = await call<DocumentRecord | null>("get_document", { id: list[0].id });
          if (document) applyDocument(document);
        }
        notify("文档已删除");
      } catch (reason) {
        setError(errorMessage(reason));
      }
    },
    [applyDocument, notify, refreshDocuments],
  );

  const newDocumentFromAi = useCallback(
    async (text: string) => {
      try {
        await persistNow();
        const created = await call<DocumentRecord>("create_document", { title: "AI 结果" });
        await call("save_document", {
          id: created.id,
          title: "AI 结果",
          contentJson: markdownToHtml(text),
          contentText: text,
          markdown: text,
        });
        const fresh = await call<DocumentRecord | null>("get_document", { id: created.id });
        if (fresh) applyDocument(fresh);
        await refreshDocuments();
        notify("已保存为新的本地文档");
      } catch (reason) {
        setError(errorMessage(reason));
      }
    },
    [applyDocument, notify, persistNow, refreshDocuments],
  );

  const saveSettings = useCallback(    async (next: Settings) => {
      try {
        const saved = await call<Settings>("save_settings", { settings: next });
        setSettings(saved);
        setError("");
        notify("设置已保存");
      } catch (reason) {
        setError(errorMessage(reason));
        throw reason;
      }
    },
    [notify],
  );

  const hidePanel = useCallback(async () => {
    await persistNow();
    await call("hide_panel", { force: true }).catch(() => undefined);
  }, [persistNow]);

  const dockSide = settings?.dockSide === "left" ? "左侧" : "右侧";

  return (
    <div className="panel-root">
      <Toolbar
        title={title}
        onTitleChange={changeTitle}
        pinned={windowState?.pinned ?? false}
        windowState={windowState}
        onNew={createDocument}
        onDocuments={() => setDrawerOpen(true)}
        onToolbox={() => setToolboxOpen(true)}
        onCopy={() => void copyText()}
        onTogglePin={togglePin}
        onSettings={() => setSettingsOpen(true)}
        onHide={() => void hidePanel()}
        onDragStart={() => {
          interaction("dragging_start");
          void call("start_dragging").catch(() => undefined);
        }}
        onDragEnd={() => interaction("dragging_end")}
      />

      <div className="panel-content">
        {loading ? (
          <div className="editor-loading">正在打开本地草稿…</div>
        ) : active ? (
          <EditorPane
            key={active.id}
            ref={editorRef}
            document={active}
            title={title}
            onTitleChange={changeTitle}
            onChange={queueContent}
            onInteraction={interaction}
            onCopy={(text) => void copyText(text)}
            saveLabel={saveLabel}
            onSelectionText={setSelectedText}
          />
        ) : (
          <div className="editor-loading">没有可编辑的文档</div>
        )}
        <AiDock
          settings={settings}
          selectedText={selectedText}
          onInteraction={interaction}
          onInsert={(text) => editorRef.current?.insertText(text)}
          onReplace={(text) => editorRef.current?.replaceSelection(text)}
          onNewDocument={(text) => void newDocumentFromAi(text)}
        />
      </div>

      <footer className="panel-statusbar">
        <span className={`status-dot ${saveLabel === "已保存" ? "is-saved" : ""}`} />
        <span>{saveLabel === "已保存" ? "本地 SQLite 已同步" : saveLabel}</span>
        <span className="status-sep" />
        <span>停靠：{dockSide}</span>
        <span className="status-sep" />
        <span>{windowState?.pinned ? "固定展开" : "自动隐藏"}</span>
        <span className="status-spacer" />
        <span>Esc 隐藏</span>
        {error && <span className="status-error" title={error}>{error}</span>}
      </footer>

      {toast && <div className="toast">{toast}</div>}

      <DocumentDrawer
        open={drawerOpen}
        documents={documents}
        activeId={active?.id ?? null}
        onClose={() => setDrawerOpen(false)}
        onSelect={(id) => void loadDocument(id)}
        onNew={() => void createDocument()}
        onDelete={(id) => void deleteDocument(id)}
      />

      <ToolboxModal
        open={toolboxOpen}
        defaultCity={settings?.defaultCity ?? ""}
        onClose={() => setToolboxOpen(false)}
      />

      {settings && (
        <SettingsModal
          open={settingsOpen}
          settings={settings}
          onClose={() => setSettingsOpen(false)}
          onSave={saveSettings}
        />
      )}
    </div>
  );
}