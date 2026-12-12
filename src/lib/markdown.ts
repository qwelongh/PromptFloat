import DOMPurify from "dompurify";
import { marked } from "marked";
import TurndownService from "turndown";

const turndown = new TurndownService({
  headingStyle: "atx",
  codeBlockStyle: "fenced",
  bulletListMarker: "-",
});

turndown.addRule("strikethrough", {
  filter: ["del", "s"],
  replacement: (content) => `~~${content}~~`,
});

export function markdownToHtml(markdown: string): string {
  if (!markdown.trim()) return "";
  const parsed = marked.parse(markdown, { async: false });
  const html = typeof parsed === "string" ? parsed : "";
  return DOMPurify.sanitize(html, { USE_PROFILES: { html: true } });
}

export function htmlToMarkdown(html: string): string {
  if (!html.trim()) return "";
  return turndown.turndown(html).trim();
}

export function htmlToText(html: string): string {
  if (!html.trim()) return "";
  const container = document.createElement("div");
  container.innerHTML = DOMPurify.sanitize(html);
  return (container.textContent ?? "").replace(/\u00a0/g, " ").trim();
}

export function markdownPreview(markdown: string): string {
  return markdownToHtml(markdown);
}