import { FilePlus2, FileText, Trash2, X } from "lucide-react";
import { cn } from "../lib/cn";
import type { DocumentSummary } from "../lib/types";

interface DocumentDrawerProps {
  open: boolean;
  documents: DocumentSummary[];
  activeId: string | null;
  onClose: () => void;
  onSelect: (id: string) => void;
  onNew: () => void;
  onDelete: (id: string) => void;
}

function formatRelative(timestamp: number): string {
  const diff = Date.now() - timestamp;
  const minute = 60_000;
  const hour = 60 * minute;
  const day = 24 * hour;
  if (diff < minute) return "刚刚";
  if (diff < hour) return `${Math.floor(diff / minute)} 分钟前`;
  if (diff < day) return `${Math.floor(diff / hour)} 小时前`;
  return new Date(timestamp).toLocaleDateString("zh-CN", { month: "numeric", day: "numeric" });
}

export default function DocumentDrawer({
  open,
  documents,
  activeId,
  onClose,
  onSelect,
  onNew,
  onDelete,
}: DocumentDrawerProps) {
  if (!open) return null;

  return (
    <div className="doc-drawer-backdrop" onPointerDown={onClose}>
      <aside className="doc-drawer" onPointerDown={(event) => event.stopPropagation()}>
        <header className="doc-drawer-head">
          <div>
            <div className="doc-drawer-eyebrow">LOCAL LIBRARY</div>
            <h2>本地文档</h2>
          </div>
          <div className="doc-drawer-head-actions">
            <button type="button" className="doc-drawer-new" onClick={onNew}>
              <FilePlus2 size={13} /> 新建
            </button>
            <button type="button" className="doc-drawer-close" onClick={onClose} aria-label="关闭文档列表">
              <X size={15} />
            </button>
          </div>
        </header>

        <div className="doc-drawer-list">
          {documents.length === 0 && <div className="doc-empty">还没有本地文档</div>}
          {documents.map((document) => (
            <div
              key={document.id}
              className={cn("doc-row", document.id === activeId && "is-active")}
              onClick={() => onSelect(document.id)}
              role="button"
              tabIndex={0}
              onKeyDown={(event) => {
                if (event.key === "Enter") onSelect(document.id);
              }}
            >
              <FileText size={14} className="doc-row-icon" />
              <div className="doc-row-copy">
                <div className="doc-row-title">{document.title || "未命名文档"}</div>
                <div className="doc-row-preview">{document.preview || "空白文档"}</div>
              </div>
              <div className="doc-row-side">
                <span>{formatRelative(document.updatedAt)}</span>
                <button
                  type="button"
                  title="删除文档"
                  onClick={(event) => {
                    event.stopPropagation();
                    onDelete(document.id);
                  }}
                >
                  <Trash2 size={12} />
                </button>
              </div>
            </div>
          ))}
        </div>
      </aside>
    </div>
  );
}