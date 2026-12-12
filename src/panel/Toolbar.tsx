import {
  Copy,
  FilePlus2,
  Files,
  Pin,
  PinOff,
  Settings,
  Wrench,
  X,
} from "lucide-react";
import Logo from "./Logo";
import { cn } from "../lib/cn";
import type { WindowSnapshot } from "../lib/types";

interface ToolbarProps {
  title: string;
  onTitleChange: (value: string) => void;
  pinned: boolean;
  windowState: WindowSnapshot | null;
  onNew: () => void;
  onDocuments: () => void;
  onToolbox: () => void;
  onCopy: () => void;
  onTogglePin: () => void;
  onSettings: () => void;
  onHide: () => void;
  onDragStart: () => void;
  onDragEnd: () => void;
}

function IconButton({
  label,
  active,
  onClick,
  children,
}: {
  label: string;
  active?: boolean;
  onClick: () => void;
  children: React.ReactNode;
}) {
  return (
    <button
      type="button"
      className={cn("toolbar-icon", active && "is-active")}
      title={label}
      aria-label={label}
      onClick={(event) => {
        event.stopPropagation();
        onClick();
      }}
    >
      {children}
    </button>
  );
}

export default function Toolbar({
  title,
  onTitleChange,
  pinned,
  windowState,
  onNew,
  onDocuments,
  onToolbox,
  onCopy,
  onTogglePin,
  onSettings,
  onHide,
  onDragStart,
  onDragEnd,
}: ToolbarProps) {
  return (
    <header
      className="pf-toolbar"
      onPointerDown={(event) => {
        if ((event.target as HTMLElement).closest("button,input")) return;
        onDragStart();
      }}
      onPointerUp={onDragEnd}
      onPointerCancel={onDragEnd}
    >
      <div className="toolbar-brand">
        <Logo size={26} />
        <div className="toolbar-brand-copy">
          <span className="toolbar-name">PromptFloat</span>
          <span className="toolbar-dot">·</span>
          <span className="toolbar-mode">
            {windowState?.pinned ? "已固定" : "贴边隐藏"}
          </span>
        </div>
      </div>

      <div className="toolbar-title toolbar-title-static" title={title}>{title || "未命名文档"}</div>

      <div className="toolbar-actions">
        <IconButton label="工具箱" onClick={onToolbox}>
          <Wrench size={15} />
        </IconButton>
        <IconButton label="文档列表" onClick={onDocuments}>
          <Files size={15} />
        </IconButton>
        <IconButton label="新建文档" onClick={onNew}>
          <FilePlus2 size={15} />
        </IconButton>
        <IconButton label="复制全文" onClick={onCopy}>
          <Copy size={15} />
        </IconButton>
        <IconButton label={pinned ? "取消固定" : "固定展开"} active={pinned} onClick={onTogglePin}>
          {pinned ? <Pin size={15} /> : <PinOff size={15} />}
        </IconButton>
        <IconButton label="设置" onClick={onSettings}>
          <Settings size={15} />
        </IconButton>
        <span className="toolbar-divider" />
        <IconButton label="隐藏面板 (Esc)" onClick={onHide}>
          <X size={15} />
        </IconButton>
      </div>
    </header>
  );
}