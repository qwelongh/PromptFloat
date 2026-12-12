use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};

use crate::settings::Settings;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DocumentRecord {
    pub id: String,
    pub title: String,
    pub content_json: String,
    pub content_text: String,
    pub markdown: String,
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DocumentSummary {
    pub id: String,
    pub title: String,
    pub preview: String,
    pub updated_at: i64,
}

pub fn data_dir() -> PathBuf {
    std::env::var_os("PROMPTFLOAT_DATA_DIR")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("APPDATA").map(PathBuf::from))
        .or_else(|| std::env::var_os("LOCALAPPDATA").map(PathBuf::from))
        .unwrap_or_else(std::env::temp_dir)
        .join("PromptFloat")
}

pub fn open() -> Result<Connection, String> {
    let mut candidates = Vec::new();
    if let Some(explicit) = std::env::var_os("PROMPTFLOAT_DATA_DIR") {
        candidates.push(PathBuf::from(explicit));
    }
    candidates.push(data_dir());
    if let Some(local) = std::env::var_os("LOCALAPPDATA") {
        candidates.push(PathBuf::from(local).join("PromptFloat"));
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(parent) = exe.parent() {
            candidates.push(parent.join("PromptFloatData"));
        }
    }
    candidates.push(std::env::temp_dir().join("PromptFloat"));

    let mut last_error = "无法定位可写数据目录".to_string();
    for dir in candidates {
        if fs::create_dir_all(&dir).is_err() {
            continue;
        }
        let path = dir.join("promptfloat.db");
        let conn = match Connection::open(&path) {
            Ok(conn) => conn,
            Err(error) => {
                last_error = format!("{}: {error}", path.display());
                continue;
            }
        };
        if let Err(error) = initialize(&conn) {
            last_error = format!("{}: {error}", path.display());
            continue;
        }
        return Ok(conn);
    }
    Err(last_error)
}

fn initialize(conn: &Connection) -> Result<(), String> {
    conn.execute_batch(
        r#"
        PRAGMA foreign_keys = ON;

        CREATE TABLE IF NOT EXISTS documents (
            id TEXT PRIMARY KEY,
            title TEXT NOT NULL,
            content_json TEXT NOT NULL DEFAULT '',
            content_text TEXT NOT NULL DEFAULT '',
            markdown TEXT NOT NULL DEFAULT '',
            created_at INTEGER NOT NULL,
            updated_at INTEGER NOT NULL
        );

        CREATE TABLE IF NOT EXISTS settings (
            key TEXT PRIMARY KEY,
            value TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS prompts (
            id TEXT PRIMARY KEY,
            name TEXT NOT NULL,
            content TEXT NOT NULL,
            created_at INTEGER NOT NULL
        );

        CREATE TABLE IF NOT EXISTS usage_records (
            id TEXT PRIMARY KEY,
            kind TEXT NOT NULL,
            detail TEXT NOT NULL DEFAULT '',
            created_at INTEGER NOT NULL
        );

        CREATE INDEX IF NOT EXISTS idx_documents_updated ON documents(updated_at DESC);
        "#,
    )
    .map_err(|error| error.to_string())?;
    seed_if_empty(conn).map_err(|error| error.to_string())?;
    Ok(())
}

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis() as i64)
        .unwrap_or(0)
}

const WELCOME_MARKDOWN: &str = "把这里当成一张随手可用的桌面便签。

- 鼠标移动到屏幕右侧边缘，面板会自动展开
- 鼠标离开后，它会自动隐藏
- 按 Esc 或右上角的 × 可以立即隐藏
- 点击图钉可以固定展开

## 接下来

Phase 3 会接入 TipTap 富文本编辑器与本地 SQLite 自动保存。";

fn seed_if_empty(conn: &Connection) -> Result<(), rusqlite::Error> {
    let count: i64 = conn.query_row("SELECT COUNT(*) FROM documents", [], |row| row.get(0))?;
    if count > 0 {
        return Ok(());
    }
    let now = now_ms();
    conn.execute(
        "INSERT INTO documents (id, title, content_json, content_text, markdown, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![
            uuid::Uuid::new_v4().to_string(),
            "欢迎使用 PromptFloat",
            "",
            "欢迎使用 PromptFloat\n把这里当成一张随手可用的桌面便签。",
            WELCOME_MARKDOWN,
            now,
            now
        ],
    )?;
    Ok(())
}

pub fn load_settings(conn: &Connection) -> Option<Settings> {
    let value: Option<String> = conn
        .query_row(
            "SELECT value FROM settings WHERE key = 'app'",
            [],
            |row| row.get(0),
        )
        .optional()
        .ok()
        .flatten();
    value
        .and_then(|json| serde_json::from_str::<Settings>(&json).ok())
        .map(Settings::sanitized)
}

pub fn save_settings(conn: &Connection, settings: &Settings) -> Result<(), rusqlite::Error> {
    let json = serde_json::to_string(settings).unwrap_or_default();
    conn.execute(
        "INSERT INTO settings (key, value) VALUES ('app', ?1)
         ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        params![json],
    )?;
    Ok(())
}

pub fn list_documents(conn: &Connection) -> Result<Vec<DocumentSummary>, rusqlite::Error> {
    let mut stmt = conn.prepare(
        "SELECT id, title, content_text, updated_at FROM documents
         ORDER BY updated_at DESC, created_at DESC",
    )?;
    let rows = stmt.query_map([], |row| {
        let text: String = row.get::<_, String>(2)?;
        let preview = text
            .replace('\n', " ")
            .replace('\r', " ")
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .chars()
            .take(86)
            .collect::<String>();
        Ok(DocumentSummary {
            id: row.get(0)?,
            title: row.get(1)?,
            preview,
            updated_at: row.get(3)?,
        })
    })?;
    rows.collect()
}

pub fn get_document(conn: &Connection, id: &str) -> Result<Option<DocumentRecord>, rusqlite::Error> {
    conn.query_row(
        "SELECT id, title, content_json, content_text, markdown, created_at, updated_at
         FROM documents WHERE id = ?1",
        params![id],
        |row| {
            Ok(DocumentRecord {
                id: row.get(0)?,
                title: row.get(1)?,
                content_json: row.get(2)?,
                content_text: row.get(3)?,
                markdown: row.get(4)?,
                created_at: row.get(5)?,
                updated_at: row.get(6)?,
            })
        },
    )
    .optional()
}

pub fn create_document(conn: &Connection, title: &str) -> Result<DocumentRecord, rusqlite::Error> {
    let now = now_ms();
    let doc = DocumentRecord {
        id: uuid::Uuid::new_v4().to_string(),
        title: if title.trim().is_empty() {
            "未命名文档".to_string()
        } else {
            title.trim().to_string()
        },
        content_json: String::new(),
        content_text: String::new(),
        markdown: String::new(),
        created_at: now,
        updated_at: now,
    };
    conn.execute(
        "INSERT INTO documents (id, title, content_json, content_text, markdown, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![
            doc.id,
            doc.title,
            doc.content_json,
            doc.content_text,
            doc.markdown,
            doc.created_at,
            doc.updated_at
        ],
    )?;
    Ok(doc)
}

pub fn save_document(
    conn: &Connection,
    id: &str,
    title: &str,
    content_json: &str,
    content_text: &str,
    markdown: &str,
) -> Result<(), rusqlite::Error> {
    let now = now_ms();
    let updated = conn.execute(
        "UPDATE documents
         SET title = ?2, content_json = ?3, content_text = ?4, markdown = ?5, updated_at = ?6
         WHERE id = ?1",
        params![id, title, content_json, content_text, markdown, now],
    )?;
    if updated == 0 {
        conn.execute(
            "INSERT INTO documents (id, title, content_json, content_text, markdown, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?6)",
            params![id, title, content_json, content_text, markdown, now],
        )?;
    }
    Ok(())
}

pub fn delete_document(conn: &Connection, id: &str) -> Result<(), rusqlite::Error> {
    conn.execute("DELETE FROM documents WHERE id = ?1", params![id])?;
    Ok(())
}