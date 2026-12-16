//! Lightweight transparent local HTTP proxy for DeepSeek API (`http://127.0.0.1:<port>`).
//!
//! Forwards requests to `https://api.deepseek.com`, preserving authorization headers and streaming
//! SSE responses in real time. Extracts the official `usage` object from both standard JSON
//! responses and SSE streaming final chunks, persisting deduplicated records in SQLite.

use crate::db::Database;
use crate::models::DeepSeekUsageEvent;
use axum::body::Body;
use axum::extract::{Request, State};
use axum::http::{HeaderName, HeaderValue, StatusCode};
use axum::response::Response;
use axum::Router;
use chrono::Local;
use futures_util::StreamExt;
use reqwest::Client;
use sha2::{Digest, Sha256};
use std::net::SocketAddr;
use std::sync::Arc;
use tokio::sync::{oneshot, Mutex};

const UPSTREAM_BASE: &str = "https://api.deepseek.com";

#[derive(Clone)]
struct ProxyState {
    client: Client,
    db: Arc<Database>,
    on_usage_recorded: Arc<dyn Fn() + Send + Sync>,
}

pub struct ProxyHandle {
    shutdown_tx: Option<oneshot::Sender<()>>,
    pub port: u16,
}

impl ProxyHandle {
    pub fn stop(mut self) {
        if let Some(tx) = self.shutdown_tx.take() {
            let _ = tx.send(());
        }
    }
}

pub struct ProxyManager {
    active: Mutex<Option<ProxyHandle>>,
}

impl ProxyManager {
    pub fn new() -> Self {
        Self {
            active: Mutex::new(None),
        }
    }

    pub async fn is_running(&self) -> bool {
        self.active.lock().await.is_some()
    }

    pub async fn sync_state(
        &self,
        enabled: bool,
        port: u16,
        client: Client,
        db: Arc<Database>,
        on_usage_recorded: Arc<dyn Fn() + Send + Sync>,
    ) -> Result<bool, String> {
        let mut guard = self.active.lock().await;
        if !enabled {
            if let Some(handle) = guard.take() {
                handle.stop();
            }
            return Ok(false);
        }

        if let Some(ref existing) = *guard {
            if existing.port == port {
                return Ok(true);
            }
            if let Some(old) = guard.take() {
                old.stop();
            }
        }

        let addr = SocketAddr::from(([127, 0, 0, 1], port));
        let listener = tokio::net::TcpListener::bind(addr)
            .await
            .map_err(|e| format!("Não foi possível iniciar proxy na porta {port}: {e}"))?;

        let state = ProxyState {
            client,
            db,
            on_usage_recorded,
        };

        let app = Router::new().fallback(proxy_handler).with_state(state);
        let (tx, rx) = oneshot::channel::<()>();

        tokio::spawn(async move {
            let server = axum::serve(listener, app).with_graceful_shutdown(async move {
                let _ = rx.await;
            });
            let _ = server.await;
        });

        *guard = Some(ProxyHandle {
            shutdown_tx: Some(tx),
            port,
        });

        Ok(true)
    }
}

async fn proxy_handler(State(state): State<ProxyState>, req: Request) -> Response {
    let method = req.method().clone();
    let path_and_query = req
        .uri()
        .path_and_query()
        .map(|pq| pq.as_str())
        .unwrap_or("/");
    let upstream_url = format!("{UPSTREAM_BASE}{path_and_query}");

    let mut req_headers = reqwest::header::HeaderMap::new();
    for (name, value) in req.headers() {
        let lower = name.as_str().to_ascii_lowercase();
        if matches!(
            lower.as_str(),
            "host" | "content-length" | "connection" | "accept-encoding"
        ) {
            continue;
        }
        if let (Ok(rn), Ok(rv)) = (
            reqwest::header::HeaderName::from_bytes(name.as_str().as_bytes()),
            reqwest::header::HeaderValue::from_bytes(value.as_bytes()),
        ) {
            req_headers.insert(rn, rv);
        }
    }

    let body_bytes = match axum::body::to_bytes(req.into_body(), 20 * 1024 * 1024).await {
        Ok(b) => b,
        Err(_) => {
            return Response::builder()
                .status(StatusCode::PAYLOAD_TOO_LARGE)
                .body(Body::from("Request body too large"))
                .unwrap();
        }
    };

    let req_model_hint = serde_json::from_slice::<serde_json::Value>(&body_bytes)
        .ok()
        .and_then(|v| v.get("model").and_then(|m| m.as_str()).map(String::from));

    let reqwest_method =
        reqwest::Method::from_bytes(method.as_str().as_bytes()).unwrap_or(reqwest::Method::POST);

    let upstream_resp = match state
        .client
        .request(reqwest_method, &upstream_url)
        .headers(req_headers)
        .body(body_bytes)
        .send()
        .await
    {
        Ok(r) => r,
        Err(e) => {
            return Response::builder()
                .status(StatusCode::BAD_GATEWAY)
                .body(Body::from(format!("DeepSeek upstream error: {e}")))
                .unwrap();
        }
    };

    let status = StatusCode::from_u16(upstream_resp.status().as_u16())
        .unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);

    let is_sse = upstream_resp
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .map(|ct| ct.to_ascii_lowercase().contains("text/event-stream"))
        .unwrap_or(false);

    let mut resp_builder = Response::builder().status(status);
    for (name, value) in upstream_resp.headers() {
        let lower = name.as_str().to_ascii_lowercase();
        if matches!(
            lower.as_str(),
            "transfer-encoding" | "connection" | "content-length" | "content-encoding"
        ) {
            continue;
        }
        if let (Ok(hn), Ok(hv)) = (
            HeaderName::from_bytes(name.as_str().as_bytes()),
            HeaderValue::from_bytes(value.as_bytes()),
        ) {
            resp_builder = resp_builder.header(hn, hv);
        }
    }

    if is_sse {
        let db = state.db.clone();
        let notify = state.on_usage_recorded.clone();
        let mut upstream_stream = upstream_resp.bytes_stream();
        let (tx, rx) = tokio::sync::mpsc::channel::<Result<bytes::Bytes, std::io::Error>>(32);

        tokio::spawn(async move {
            let mut line_buf = String::new();
            let mut captured_id: Option<String> = None;
            let mut captured_model: Option<String> = req_model_hint;
            let mut captured_usage: Option<serde_json::Value> = None;

            while let Some(chunk_res) = upstream_stream.next().await {
                match chunk_res {
                    Ok(bytes) => {
                        if let Ok(text) = std::str::from_utf8(&bytes) {
                            line_buf.push_str(text);
                            while let Some(pos) = line_buf.find('\n') {
                                let line = line_buf[..pos].trim().to_string();
                                line_buf.drain(..=pos);
                                if let Some(data) = line.strip_prefix("data:") {
                                    let trimmed = data.trim();
                                    if trimmed != "[DONE]" && trimmed.starts_with('{') {
                                        if let Ok(json) =
                                            serde_json::from_str::<serde_json::Value>(trimmed)
                                        {
                                            if captured_id.is_none() {
                                                captured_id = json
                                                    .get("id")
                                                    .and_then(|v| v.as_str())
                                                    .map(String::from);
                                            }
                                            if let Some(m) =
                                                json.get("model").and_then(|v| v.as_str())
                                            {
                                                captured_model = Some(m.to_string());
                                            }
                                            if let Some(u) = json.get("usage") {
                                                if !u.is_null() {
                                                    captured_usage = Some(u.clone());
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        if tx.send(Ok(bytes)).await.is_err() {
                            break;
                        }
                    }
                    Err(e) => {
                        let _ = tx.send(Err(std::io::Error::other(e.to_string()))).await;
                        break;
                    }
                }
            }

            if let Some(usage) = captured_usage {
                if record_usage_object(
                    &db,
                    captured_id.as_deref(),
                    captured_model.as_deref(),
                    &usage,
                ) {
                    notify();
                }
            }
        });

        let stream = futures_util::stream::unfold(rx, |mut rx| async move {
            rx.recv().await.map(|item| (item, rx))
        });
        return resp_builder.body(Body::from_stream(stream)).unwrap();
    }

    // Non-streaming response: inspect JSON for `usage`, forward untouched bytes
    let resp_bytes = match upstream_resp.bytes().await {
        Ok(b) => b,
        Err(e) => {
            return Response::builder()
                .status(StatusCode::BAD_GATEWAY)
                .body(Body::from(format!("Error reading DeepSeek response: {e}")))
                .unwrap();
        }
    };

    if status.is_success() {
        if let Ok(json) = serde_json::from_slice::<serde_json::Value>(&resp_bytes) {
            if let Some(usage) = json.get("usage") {
                if !usage.is_null() {
                    let id = json.get("id").and_then(|v| v.as_str());
                    let model = json
                        .get("model")
                        .and_then(|v| v.as_str())
                        .or(req_model_hint.as_deref());
                    if record_usage_object(&state.db, id, model, usage) {
                        (state.on_usage_recorded)();
                    }
                }
            }
        }
    }

    resp_builder.body(Body::from(resp_bytes)).unwrap()
}

pub fn record_usage_object(
    db: &Database,
    response_id: Option<&str>,
    model: Option<&str>,
    usage: &serde_json::Value,
) -> bool {
    let prompt_tokens = usage
        .get("prompt_tokens")
        .or_else(|| usage.get("input_tokens"))
        .and_then(|v| v.as_i64())
        .unwrap_or(0);
    let completion_tokens = usage
        .get("completion_tokens")
        .or_else(|| usage.get("output_tokens"))
        .and_then(|v| v.as_i64())
        .unwrap_or(0);
    let cache_hit = usage
        .get("prompt_cache_hit_tokens")
        .or_else(|| {
            usage
                .get("prompt_tokens_details")
                .and_then(|d| d.get("cached_tokens"))
        })
        .and_then(|v| v.as_i64())
        .unwrap_or(0);
    let cache_write = usage
        .get("cache_creation_input_tokens")
        .and_then(|v| v.as_i64())
        .unwrap_or(0);

    // DeepSeek's `prompt_tokens` equals `prompt_cache_hit_tokens + prompt_cache_miss_tokens`.
    // Keep non-cached input separate when `prompt_cache_miss_tokens` is provided so input + cache doesn't double count.
    let input_uncached = usage
        .get("prompt_cache_miss_tokens")
        .and_then(|v| v.as_i64())
        .unwrap_or_else(|| (prompt_tokens - cache_hit).max(0));

    let total_tokens = usage
        .get("total_tokens")
        .and_then(|v| v.as_i64())
        .filter(|&t| t > 0)
        .unwrap_or(prompt_tokens + completion_tokens);

    if total_tokens <= 0 {
        return false;
    }

    let now_ts = Local::now().timestamp();
    let model_name = model
        .filter(|m| !m.trim().is_empty())
        .unwrap_or("deepseek-chat")
        .to_string();

    let event_key = match response_id.filter(|id| !id.trim().is_empty()) {
        Some(id) => format!("proxy:{id}"),
        None => {
            let mut hasher = Sha256::new();
            hasher.update(format!(
                "{now_ts}|{model_name}|{input_uncached}|{completion_tokens}|{cache_hit}|{total_tokens}"
            ));
            format!("proxy:anon:{}", hex::encode(hasher.finalize()))
        }
    };

    let event = DeepSeekUsageEvent {
        event_key,
        source: "proxy".into(),
        occurred_at: now_ts,
        model: model_name,
        input_tokens: input_uncached,
        output_tokens: completion_tokens,
        cache_read_tokens: cache_hit,
        cache_write_tokens: cache_write,
        total_tokens,
        request_count: 1,
        request_id: response_id.map(String::from),
    };

    db.upsert_deepseek_event(&event).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_deepseek_usage_and_deduplicates_response_id() {
        let db = Database::open_in_memory().unwrap();
        let usage = serde_json::json!({
            "prompt_tokens": 1200,
            "completion_tokens": 300,
            "total_tokens": 1500,
            "prompt_cache_hit_tokens": 800,
            "prompt_cache_miss_tokens": 400
        });

        assert!(record_usage_object(
            &db,
            Some("chatcmpl-ds-123"),
            Some("deepseek-chat"),
            &usage
        ));
        // Simulated retry / duplicate streaming frame with same response id
        assert!(record_usage_object(
            &db,
            Some("chatcmpl-ds-123"),
            Some("deepseek-chat"),
            &usage
        ));

        let (week, _) = db.query_deepseek_summaries(Local::now(), false).unwrap();
        assert_eq!(week.totals.request_count, 1);
        assert_eq!(week.totals.input_tokens, 400);
        assert_eq!(week.totals.cache_read_tokens, 800);
        assert_eq!(week.totals.output_tokens, 300);
        assert_eq!(week.totals.total_tokens, 1500);
    }
}
