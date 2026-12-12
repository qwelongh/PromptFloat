import {
  forwardRef,
  useCallback,
  useEffect,
  useImperativeHandle,
  useMemo,
  useRef,
  useState,
} from "react";
import { EditorContent, useEditor } from "@tiptap/react";
import StarterKit from "@tiptap/starter-kit";
import Placeholder from "@tiptap/extension-placeholder";
import Link from "@tiptap/extension-link";
import {
  Bold,
  Code2,
  Copy,
  Heading1,
  Heading2,
  Italic,
  List,
  ListOrdered,
  Quote,
  Redo2,
  Undo2,
} from "lucide-react";
import { cn } from "../lib/cn";
import { htmlToMarkdown, htmlToText, markdownToHtml } from "../lib/markdown";
import type { DocumentRecord } from "../lib/types";

export interface EditorPaneHandle {
  getSelection: () => string;
  insertText: (text: string) => void;
  replaceSelection: (text: string) => void;
}

interface EditorPaneProps {
  document: DocumentRecord;
  title: string;
  onTitleChange: (title: string) => void;
  onChange: (payload: { contentJson: string; contentText: string; markdown: string }) => void;
  onInteraction: (kind: "typing" | "selecting") => void;
  onCopy: (text?: string) => void;
  saveLabel: string;
  onSelectionText?: (text: string) => void;
}

type Mode = "rich" | "markdown";

const EditorPane = forwardRef<EditorPaneHandle, EditorPaneProps>(function EditorPane({
  document,
  title,
  onTitleChange,
  onChange,
  onInteraction,
  onCopy,
  saveLabel,
  onSelectionText,
}: EditorPaneProps, ref) {
  const initialHtml = useMemo(() => {
    if (document.contentJson.trim().startsWith("<")) {
      return document.contentJson;
    }
    return markdownToHtml(document.markdown);
  }, [document.id, document.contentJson, document.markdown]);

  const [mode, setMode] = useState<Mode>("rich");
  const [markdown, setMarkdown] = useState(document.markdown);
  const markdownRef = useRef<HTMLTextAreaElement>(null);
  const lastReported = useRef("");
  const changeRef = useRef(onChange);
  changeRef.current = onChange;

  const report = useCallback((html: string) => {
    const nextMarkdown = htmlToMarkdown(html);
    const nextText = htmlToText(html);
    const signature = `${html}\u0000${nextMarkdown}`;
    if (signature === lastReported.current) return;
    lastReported.current = signature;
    setMarkdown(nextMarkdown);
    changeRef.current({ contentJson: html, contentText: nextText, markdown: nextMarkdown });
  }, []);

  const editor = useEditor({
    extensions: [
      StarterKit.configure({
        heading: { levels: [1, 2, 3] },
        link: false,
      }),
      Link.configure({
        openOnClick: false,
        autolink: true,
        HTMLAttributes: { rel: "noopener noreferrer" },
      }),
      Placeholder.configure({
        placeholder: "随手记下一点什么。Prompt、灵感、代码片段，都会自动留在本地。",
      }),
    ],
    content: initialHtml,
    editorProps: {
      attributes: {
        class: "tiptap-content",
        spellcheck: "false",
      },
    },
    onUpdate: ({ editor: current }) => {
      report(current.getHTML());
      onInteraction("typing");
    },
    onSelectionUpdate: ({ editor: current }) => {
      onInteraction("selecting");
      const { from, to } = current.state.selection;
      onSelectionText?.(current.state.doc.textBetween(from, to, "\n"));
    },
  });

  useEffect(() => {
    if (!editor) return;
    lastReported.current = "";
    const html = initialHtml;
    if (editor.getHTML() !== html) {
      editor.commands.setContent(html, { emitUpdate: false });
    }
    setMarkdown(document.markdown);
  }, [editor, document.id]); // eslint-disable-line react-hooks/exhaustive-deps

  const selectedText = () => {
    if (!editor) return "";
    const { from, to } = editor.state.selection;
    return editor.state.doc.textBetween(from, to, "\n").trim();
  };

  const applyMarkdown = (next: string) => {
    setMarkdown(next);
    const html = markdownToHtml(next);
    const text = htmlToText(html);
    onChange({ contentJson: html, contentText: text, markdown: next });
    onInteraction("typing");
    if (editor) {
      editor.commands.setContent(html, { emitUpdate: false });
    }
  };

  useImperativeHandle(
    ref,
    () => ({
      getSelection: () => {
        if (mode === "rich") return selectedText();
        const area = markdownRef.current;
        if (!area) return "";
        return markdown.slice(area.selectionStart, area.selectionEnd).trim();
      },
      insertText: (text: string) => {
        if (mode === "rich" && editor) {
          editor.chain().focus().insertContent(`\n${text}`).run();
        } else {
          applyMarkdown(`${markdown}${markdown ? "\n\n" : ""}${text}`);
        }
      },
      replaceSelection: (text: string) => {
        if (mode === "rich" && editor) {
          const { from, to } = editor.state.selection;
          editor.chain().focus().insertContentAt({ from, to }, text).run();
        } else {
          applyMarkdown(text);
        }
      },
    }),
    [editor, markdown, mode],
  );

  const wordCount = editor
    ? editor.getText().trim().split(/\s+/).filter(Boolean).length
    : markdown.trim().split(/\s+/).filter(Boolean).length;

  return (
    <section className="editor-shell">
      <div className="editor-toolbar">
        <div className="editor-toolbar-group">
          {mode === "rich" ? (
            <>
              <button type="button" title="一级标题" onClick={() => editor?.chain().focus().toggleHeading({ level: 1 }).run()}>
                <Heading1 size={14} />
              </button>
              <button type="button" title="二级标题" onClick={() => editor?.chain().focus().toggleHeading({ level: 2 }).run()}>
                <Heading2 size={14} />
              </button>
              <span className="editor-toolbar-sep" />
              <button type="button" title="加粗" onClick={() => editor?.chain().focus().toggleBold().run()}>
                <Bold size={14} />
              </button>
              <button type="button" title="斜体" onClick={() => editor?.chain().focus().toggleItalic().run()}>
                <Italic size={14} />
              </button>
              <span className="editor-toolbar-sep" />
              <button type="button" title="无序列表" onClick={() => editor?.chain().focus().toggleBulletList().run()}>
                <List size={14} />
              </button>
              <button type="button" title="有序列表" onClick={() => editor?.chain().focus().toggleOrderedList().run()}>
                <ListOrdered size={14} />
              </button>
              <button type="button" title="引用" onClick={() => editor?.chain().focus().toggleBlockquote().run()}>
                <Quote size={14} />
              </button>
              <button type="button" title="代码块" onClick={() => editor?.chain().focus().toggleCodeBlock().run()}>
                <Code2 size={14} />
              </button>
              <span className="editor-toolbar-sep" />
              <button type="button" title="撤销" onClick={() => editor?.chain().focus().undo().run()}>
                <Undo2 size={14} />
              </button>
              <button type="button" title="重做" onClick={() => editor?.chain().focus().redo().run()}>
                <Redo2 size={14} />
              </button>
            </>
          ) : (
            <span className="editor-mode-note">Markdown 源码模式</span>
          )}
        </div>
        <div className="editor-toolbar-group">
          <button
            type="button"
            className={cn("editor-mode-btn", mode === "markdown" && "is-active")}
            onClick={() => {
              if (mode === "rich") {
                const next = htmlToMarkdown(editor?.getHTML() ?? initialHtml);
                setMarkdown(next);
                setMode("markdown");
              } else {
                applyMarkdown(markdown);
                setMode("rich");
              }
            }}
          >
            MD
          </button>
          <span className={cn("save-pill", saveLabel === "已保存" && "is-saved")}>{saveLabel}</span>
          <button type="button" title="复制全文" onClick={() => onCopy(mode === "rich" ? editor?.getText() : markdown)}>
            <Copy size={14} />
          </button>
          <button type="button" title="复制选中" onClick={() => onCopy(mode === "rich" ? selectedText() : undefined)}>
            <span className="copy-selection-label">选区</span>
          </button>
        </div>
      </div>

      <div className="editor-title-row">
        <input
          className="editor-title-input"
          value={title}
          onChange={(event) => onTitleChange(event.target.value)}
          placeholder="未命名文档"
          spellCheck={false}
          onFocus={() => onInteraction("typing")}
        />
        <span className="editor-kicker">LOCAL DRAFT</span>
      </div>

      <div className="editor-canvas">
        {mode === "rich" ? (
          <EditorContent editor={editor} />
        ) : (
          <textarea
            ref={markdownRef}
            className="editor-textarea editor-markdown-textarea"
            value={markdown}
            onChange={(event) => applyMarkdown(event.target.value)}
            onSelect={() => {
              onInteraction("selecting");
              const area = markdownRef.current;
              if (area) onSelectionText?.(markdown.slice(area.selectionStart, area.selectionEnd));
            }}
            spellCheck={false}
          />
        )}
      </div>

      <footer className="editor-footer">
        <span>{wordCount} 词</span>
        <span>{(editor?.getText() ?? markdown).length} 字符</span>
        <span className="editor-footer-spacer" />
        <span>{mode === "rich" ? "TipTap 富文本" : "Markdown 源码"}</span>
      </footer>
    </section>
  );
});

export default EditorPane;