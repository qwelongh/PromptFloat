use std::sync::atomic::Ordering;
use std::time::Duration;

use futures_util::StreamExt;
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager};

use crate::credentials;
use crate::state::AppState;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessage {
    pub role: String,
    pub content: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AiChatRequest {
    pub request_id: u64,
    pub system: String,
    pub messages: Vec<ChatMessage>,
    pub temperature: Option<f64>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct ChunkPayload {
    request_id: u64,
    delta: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct DonePayload {
    request_id: u64,
    content: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct ErrorPayload {
    request_id: u64,
    message: String,
}

#[derive(Debug, Clone)]
struct ApiConfig {
    base_url: String,
    model: String,
    api_key: String,
    stream: bool,
}

fn endpoint(base_url: &str) -> Result<String, String> {
    let base = base_url.trim().trim_end_matches('/');
    if base.is_empty() {
        return Err("API Base URL 不能为空".to_string());
    }
    if base.ends_with("/chat/completions") {
        Ok(base.to_string())
    } else {
        Ok(format!("{base}/chat/completions"))
    }
}

fn resolve_config(app: &AppHandle, api_key_override: Option<String>) -> Result<ApiConfig, String> {
    let state = app.state::<AppState>();
    let settings = state.settings.read().unwrap().clone();
    let api_key = api_key_override
        .filter(|key| !key.trim().is_empty())
        .or_else(credentials::read_api_key)
        .ok_or_else(|| "尚未配置 API Key。请在设置中保存到 Windows 凭据管理器。".to_string())?;
    if settings.model_name.trim().is_empty() {
        return Err("Model Name 不能为空".to_string());
    }
    Ok(ApiConfig {
        base_url: settings.api_base_url,
        model: settings.model_name,
        api_key,
        stream: settings.stream,
    })
}

fn client() -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(15))
        .timeout(Duration::from_secs(120))
        .build()
        .map_err(|error| format!("初始化网络客户端失败：{error}"))
}

async fn api_error(response: reqwest::Response) -> String {
    let status = response.status();
    let body = response.text().await.unwrap_or_default();
    let detail = serde_json::from_str::<serde_json::Value>(&body)
        .ok()
        .and_then(|value| {
            value
                .get("error")
                .and_then(|error| error.get("message"))
                .and_then(|message| message.as_str())
                .map(ToString::to_string)
                .or_else(|| value.get("message").and_then(|m| m.as_str()).map(ToString::to_string))
        })
        .unwrap_or_else(|| body.chars().take(500).collect());
    format!("API 请求失败（HTTP {status}）：{detail}")
}

fn extract_delta(value: &serde_json::Value) -> Option<String> {
    let choices = value.get("choices")?.as_array()?;
    let first = choices.first()?;
    first
        .get("delta")
        .and_then(|delta| delta.get("content"))
        .and_then(|content| content.as_str())
        .map(ToString::to_string)
        .or_else(|| {
            first
                .get("message")
                .and_then(|message| message.get("content"))
                .and_then(|content| content.as_str())
                .map(ToString::to_string)
        })
        .or_else(|| {
            first
                .get("text")
                .and_then(|text| text.as_str())
                .map(ToString::to_string)
        })
}

#[tauri::command]
pub fn save_api_key(api_key: String) -> Result<(), String> {
    if api_key.trim().is_empty() {
        return Err("API Key 不能为空".to_string());
    }
    credentials::save_api_key(api_key.trim())
}

#[tauri::command]
pub fn has_api_key() -> bool {
    credentials::has_api_key()
}

#[tauri::command]
pub fn delete_api_key() -> Result<(), String> {
    credentials::delete_api_key()
}

#[tauri::command]
pub async fn test_ai_connection(
    app: AppHandle,
    base_url: Option<String>,
    model: Option<String>,
    api_key: Option<String>,
) -> Result<String, String> {
    let mut config = resolve_config(&app, api_key)?;
    if let Some(base_url) = base_url.filter(|value| !value.trim().is_empty()) {
        config.base_url = base_url;
    }
    if let Some(model) = model.filter(|value| !value.trim().is_empty()) {
        config.model = model;
    }
    let endpoint = endpoint(&config.base_url)?;
    let body = serde_json::json!({
        "model": config.model,
        "messages": [{ "role": "user", "content": "ping" }],
        "stream": false,
        "temperature": 0.0
    });
    let response = client()?
        .post(endpoint)
        .bearer_auth(&config.api_key)
        .header("Content-Type", "application/json")
        .json(&body)
        .send()
        .await
        .map_err(|error| format!("连接失败：{error}"))?;
    if !response.status().is_success() {
        return Err(api_error(response).await);
    }
    let value: serde_json::Value = response
        .json()
        .await
        .map_err(|error| format!("无法解析服务端响应：{error}"))?;
    let reply = value
        .get("choices")
        .and_then(|choices| choices.get(0))
        .and_then(|choice| choice.get("message"))
        .and_then(|message| message.get("content"))
        .and_then(|content| content.as_str())
        .unwrap_or("");
    Ok(format!("连接成功 · {} · {}", config.model, reply.chars().take(40).collect::<String>()))
}

#[tauri::command]
pub fn start_ai_chat(app: AppHandle, request: AiChatRequest) -> Result<u64, String> {
    let config = resolve_config(&app, None)?;
    let state = app.state::<AppState>();
    let request_id = if request.request_id == 0 {
        state.ai_request_id.fetch_add(1, Ordering::SeqCst) + 1
    } else {
        request.request_id
    };
    state.ai_request_id.store(request_id, Ordering::SeqCst);
    state.ai_cancel.store(false, Ordering::SeqCst);

    let app_for_task = app.clone();
    tauri::async_runtime::spawn(async move {
        if let Err(message) = run_chat(app_for_task.clone(), request_id, request, config).await {
            let _ = app_for_task.emit(
                "ai-error",
                ErrorPayload {
                    request_id,
                    message,
                },
            );
        }
    });
    Ok(request_id)
}

#[tauri::command]
pub fn stop_ai_chat(app: AppHandle) {
    app.state::<AppState>()
        .ai_cancel
        .store(true, Ordering::SeqCst);
}

async fn run_chat(
    app: AppHandle,
    request_id: u64,
    request: AiChatRequest,
    config: ApiConfig,
) -> Result<(), String> {
    let endpoint = endpoint(&config.base_url)?;
    let mut messages = Vec::new();
    if !request.system.trim().is_empty() {
        messages.push(serde_json::json!({
            "role": "system",
            "content": request.system
        }));
    }
    for message in request.messages {
        messages.push(serde_json::json!({
            "role": message.role,
            "content": message.content
        }));
    }
    let mut body = serde_json::json!({
        "model": config.model,
        "messages": messages,
        "stream": config.stream
    });
    if let Some(temperature) = request.temperature {
        body["temperature"] = serde_json::json!(temperature);
    }

    let response = client()?
        .post(endpoint)
        .bearer_auth(&config.api_key)
        .header("Content-Type", "application/json")
        .json(&body)
        .send()
        .await
        .map_err(|error| {
            if error.is_timeout() {
                "请求超时，请检查 Base URL、网络或代理设置".to_string()
            } else {
                format!("网络请求失败：{error}")
            }
        })?;

    if !response.status().is_success() {
        return Err(api_error(response).await);
    }

    let state = app.state::<AppState>();
    let cancelled = || {
        state.ai_cancel.load(Ordering::SeqCst)
            || state.ai_request_id.load(Ordering::SeqCst) != request_id
    };

    if !config.stream {
        let value: serde_json::Value = response
            .json()
            .await
            .map_err(|error| format!("无法解析服务端响应：{error}"))?;
        let content = extract_delta(&value).unwrap_or_default();
        if cancelled() {
            return Ok(());
        }
        let _ = app.emit(
            "ai-chunk",
            ChunkPayload {
                request_id,
                delta: content.clone(),
            },
        );
        let _ = app.emit(
            "ai-done",
            DonePayload {
                request_id,
                content,
            },
        );
        return Ok(());
    }

    let mut stream = response.bytes_stream();
    let mut buffer = String::new();
    let mut content = String::new();

    while let Some(chunk) = stream.next().await {
        if cancelled() {
            return Ok(());
        }
        let bytes = chunk.map_err(|error| format!("读取流式响应失败：{error}"))?;
        buffer.push_str(&String::from_utf8_lossy(&bytes).replace("\r\n", "\n"));

        loop {
            let Some(index) = buffer.find("\n\n") else {
                break;
            };
            let event = buffer[..index].to_string();
            buffer = buffer[index + 2..].to_string();
            for line in event.lines() {
                let Some(data) = line.strip_prefix("data:") else {
                    continue;
                };
                let data = data.trim();
                if data.is_empty() {
                    continue;
                }
                if data == "[DONE]" {
                    let _ = app.emit(
                        "ai-done",
                        DonePayload {
                            request_id,
                            content: content.clone(),
                        },
                    );
                    return Ok(());
                }
                if let Ok(value) = serde_json::from_str::<serde_json::Value>(data) {
                    if let Some(delta) = extract_delta(&value) {
                        if delta.is_empty() {
                            continue;
                        }
                        content.push_str(&delta);
                        let _ = app.emit(
                            "ai-chunk",
                            ChunkPayload {
                                request_id,
                                delta,
                            },
                        );
                    }
                }
            }
        }
    }

    let _ = app.emit(
        "ai-done",
        DonePayload {
            request_id,
            content,
        },
    );
    Ok(())
}