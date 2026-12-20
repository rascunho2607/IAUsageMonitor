//! DeepSeek API integration:
//! 1. Official balance endpoint: `GET https://api.deepseek.com/user/balance` (DPAPI-protected API key).
//! 2. Local token & cost history aggregation (SQLite) from:
//!    - Built-in local transparent proxy (`127.0.0.1:<port>`) capturing exact `usage` payloads
//!    - Automatic read-only sync from Claude `deepseek-delegate` local usage log (`~/.claude/deepseek-delegate/usage.jsonl`)
//!    - Official DeepSeek Console CSV exports (`amount-*.csv` and `cost-*.csv`) + generic CSV fallback
//!    - Optional read-only sync from local OpenCode SQLite DB (`opencode.db`) for DeepSeek models
//!
//! DeepSeek does not expose an official historical token usage API endpoint.
//! This module is completely explicit about that limitation and never fabricates retroactive totals.

use crate::db::Database;
use crate::models::{
    AppSettings, ConnectionStatus, CsvImportResult, DeepSeekBalance, DeepSeekCostEvent,
    DeepSeekData, DeepSeekUsageEvent, IntegrationDiagnostic,
};
use chrono::{DateTime, Local, NaiveDate, NaiveDateTime, TimeZone, Utc};
use reqwest::Client;
use rusqlite::{Connection, OpenFlags};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};

pub const BALANCE_ENDPOINT: &str = "https://api.deepseek.com/user/balance";
pub const SECRET_KEY_NAME: &str = "deepseek_api_key";

#[derive(Debug, Deserialize)]
struct BalanceApiResponse {
    is_available: Option<bool>,
    balance_infos: Option<Vec<BalanceInfoItem>>,
}

#[derive(Debug, Deserialize)]
struct BalanceInfoItem {
    currency: Option<String>,
    total_balance: Option<String>,
    granted_balance: Option<String>,
    topped_up_balance: Option<String>,
}

pub fn diagnostic(
    settings: &AppSettings,
    current: &DeepSeekData,
) -> IntegrationDiagnostic {
    let has_delegate = claude_delegate_usage_path().is_some_and(|p| p.exists());
    let auth_source = if current.has_api_key && has_delegate {
        "API Key (Windows DPAPI) + Claude deepseek-delegate + Proxy local".to_string()
    } else if current.has_api_key {
        "API Key (Windows DPAPI) + Proxy local".to_string()
    } else if has_delegate {
        "Claude deepseek-delegate (~/.claude/deepseek-delegate/usage.jsonl)".to_string()
    } else if settings.deepseek_proxy_enabled {
        format!("Proxy local ({})", current.proxy_url)
    } else {
        "Nenhuma fonte configurada".to_string()
    };

    IntegrationDiagnostic {
        id: "deepseek".into(),
        name: "DeepSeek API".into(),
        status: current.status.clone(),
        auth_source,
        auth_detected: current.has_api_key || current.proxy_running || has_delegate,
        endpoint: BALANCE_ENDPOINT.into(),
        notes: "A API DeepSeek oferece saldo oficial (/user/balance), mas não disponibiliza endpoint histórico de tokens. O histórico sincroniza automaticamente ~/.claude/deepseek-delegate/usage.jsonl (quando presente), chamadas do proxy local, CSVs oficiais importados (amount/cost) ou OpenCode (se ativado).".into(),
        last_sync: current.last_updated.clone(),
        last_error: current.raw_error.clone(),
    }
}

async fn fetch_balance(
    client: &Client,
    api_key: &str,
) -> Result<DeepSeekBalance, (ConnectionStatus, String)> {
    let resp = client
        .get(BALANCE_ENDPOINT)
        .header("Authorization", format!("Bearer {api_key}"))
        .header("Accept", "application/json")
        .send()
        .await
        .map_err(|e| (ConnectionStatus::Unavailable, e.to_string()))?;

    let code = resp.status().as_u16();
    if code == 401 || code == 403 {
        return Err((
            ConnectionStatus::Expired,
            "Chave da API DeepSeek inválida ou revogada.".into(),
        ));
    }
    if !resp.status().is_success() {
        return Err((
            ConnectionStatus::Unavailable,
            format!("Endpoint /user/balance retornou HTTP {code}."),
        ));
    }

    let body: BalanceApiResponse = resp
        .json()
        .await
        .map_err(|e| (ConnectionStatus::Error, format!("JSON inválido: {e}")))?;

    let info = body.balance_infos.and_then(|mut list| {
        list.iter()
            .position(|i| i.currency.as_deref() == Some("USD"))
            .map(|idx| list.remove(idx))
            .or_else(|| list.into_iter().next())
    });

    Ok(DeepSeekBalance {
        is_available: body.is_available.unwrap_or(false),
        currency: info
            .as_ref()
            .and_then(|i| i.currency.clone())
            .unwrap_or_else(|| "USD".into()),
        total_balance: info
            .as_ref()
            .and_then(|i| i.total_balance.clone())
            .unwrap_or_else(|| "0.00".into()),
        granted_balance: info.as_ref().and_then(|i| i.granted_balance.clone()),
        topped_up_balance: info.and_then(|i| i.topped_up_balance),
    })
}

/// Optional read-only ingestion of local OpenCode SQLite sessions for DeepSeek models.
/// Deduplicated strictly by `opencode:<message_id>`.
pub fn sync_opencode_deepseek(db: &Database) -> usize {
    let Some(home) = dirs::home_dir() else {
        return 0;
    };
    let opencode_db = home
        .join(".local")
        .join("share")
        .join("opencode")
        .join("opencode.db");
    if !opencode_db.exists() {
        return 0;
    }

    let Ok(conn) = Connection::open_with_flags(
        &opencode_db,
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    ) else {
        return 0;
    };

    let Ok(mut stmt) = conn.prepare(
        "SELECT id, time_created, data FROM session_message WHERE type = 'assistant'",
    ) else {
        return 0;
    };

    let mut inserted = 0usize;
    let rows = stmt.query_map([], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, i64>(1)?,
            row.get::<_, String>(2)?,
        ))
    });

    let Ok(iter) = rows else {
        return 0;
    };

    for row in iter.flatten() {
        let (msg_id, time_created, raw_json) = row;
        let Ok(val) = serde_json::from_str::<serde_json::Value>(&raw_json) else {
            continue;
        };

        let model_id = val
            .get("model")
            .and_then(|m| m.get("id"))
            .and_then(|v| v.as_str())
            .unwrap_or("");
        let provider_id = val
            .get("model")
            .and_then(|m| m.get("providerID"))
            .and_then(|v| v.as_str())
            .unwrap_or("");

        if !model_id.to_ascii_lowercase().contains("deepseek")
            && !provider_id.to_ascii_lowercase().contains("deepseek")
        {
            continue;
        }

        let Some(tokens) = val.get("tokens") else {
            continue;
        };

        let input = tokens.get("input").and_then(|v| v.as_i64()).unwrap_or(0);
        let output = tokens.get("output").and_then(|v| v.as_i64()).unwrap_or(0)
            + tokens.get("reasoning").and_then(|v| v.as_i64()).unwrap_or(0);
        let cache_read = tokens
            .get("cache")
            .and_then(|c| c.get("read"))
            .and_then(|v| v.as_i64())
            .unwrap_or(0);
        let cache_write = tokens
            .get("cache")
            .and_then(|c| c.get("write"))
            .and_then(|v| v.as_i64())
            .unwrap_or(0);
        let total = input + output + cache_read + cache_write;
        if total <= 0 {
            continue;
        }

        let occurred_at = if time_created > 1_000_000_000_000 {
            time_created / 1000
        } else {
            time_created
        };

        let event = DeepSeekUsageEvent {
            event_key: format!("opencode:{msg_id}"),
            source: "opencode".into(),
            occurred_at,
            model: if model_id.is_empty() {
                "deepseek".into()
            } else {
                model_id.into()
            },
            input_tokens: input,
            output_tokens: output,
            cache_read_tokens: cache_read,
            cache_write_tokens: cache_write,
            total_tokens: total,
            request_count: 1,
            request_id: Some(msg_id),
        };

        if let Ok((true, _)) = db.upsert_deepseek_event(&event) {
            inserted += 1;
        }
    }

    inserted
}

fn claude_delegate_usage_path() -> Option<PathBuf> {
    dirs::home_dir().map(|home| {
        home.join(".claude")
            .join("deepseek-delegate")
            .join("usage.jsonl")
    })
}

/// Automatic read-only ingestion of Claude's `deepseek-delegate` local usage log
/// (`~/.claude/deepseek-delegate/usage.jsonl`).
/// Captures exact tokens (`prompt_tokens`, `completion_tokens`, `cache_hit_tokens`),
/// request steps, model, and exact `cost_usd`, deduplicated per job/entry.
pub fn sync_claude_deepseek_delegate(db: &Database) -> usize {
    let Some(path) = claude_delegate_usage_path() else {
        return 0;
    };
    sync_claude_deepseek_delegate_from_path(db, &path)
}

pub fn sync_claude_deepseek_delegate_from_path(db: &Database, path: &Path) -> usize {
    let Ok(file) = File::open(path) else {
        return 0;
    };
    let reader = BufReader::new(file);
    let mut inserted = 0usize;

    for line_res in reader.lines() {
        let Ok(line) = line_res else {
            continue;
        };
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let Ok(val) = serde_json::from_str::<serde_json::Value>(trimmed) else {
            continue;
        };

        let Some(ts_raw) = val.get("ts").and_then(|v| v.as_str()) else {
            continue;
        };
        let Some(occurred_at) = parse_flexible_timestamp(ts_raw) else {
            continue;
        };

        let model = val
            .get("api_model")
            .and_then(|v| v.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .or_else(|| {
                val.get("model")
                    .and_then(|v| v.as_str())
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
            })
            .unwrap_or("deepseek")
            .to_string();

        let prompt_tokens = val
            .get("prompt_tokens")
            .and_then(|v| v.as_i64())
            .unwrap_or(0)
            .max(0);
        let completion_tokens = val
            .get("completion_tokens")
            .and_then(|v| v.as_i64())
            .unwrap_or(0)
            .max(0);
        let cache_hit = val
            .get("cache_hit_tokens")
            .and_then(|v| v.as_i64())
            .unwrap_or(0)
            .max(0);

        let total_tokens = prompt_tokens + completion_tokens;
        let cost_usd = val
            .get("cost_usd")
            .and_then(|v| v.as_f64())
            .unwrap_or(0.0)
            .max(0.0);

        if total_tokens <= 0 && cost_usd <= 0.0 {
            continue;
        }

        // `prompt_tokens` already includes `cache_hit_tokens` (matches DeepSeek Console CSV).
        let input_uncached = (prompt_tokens - cache_hit).max(0);
        let request_count = val
            .get("steps")
            .and_then(|v| v.as_i64())
            .filter(|&s| s > 0)
            .unwrap_or(1);

        let job_id = val
            .get("job_id")
            .and_then(|v| v.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(String::from);

        let event_key = if let Some(ref jid) = job_id {
            format!("claude_delegate:job:{jid}")
        } else {
            let tool = val.get("tool").and_then(|v| v.as_str()).unwrap_or("");
            let mut hasher = Sha256::new();
            hasher.update(format!(
                "{ts_raw}|{tool}|{model}|{prompt_tokens}|{completion_tokens}|{cache_hit}|{cost_usd:.10}"
            ));
            let digest = hex::encode(hasher.finalize());
            format!("claude_delegate:{}", &digest[..32])
        };

        if total_tokens > 0 {
            let event = DeepSeekUsageEvent {
                event_key: event_key.clone(),
                source: "claude_delegate".into(),
                occurred_at,
                model: model.clone(),
                input_tokens: input_uncached,
                output_tokens: completion_tokens,
                cache_read_tokens: cache_hit,
                cache_write_tokens: 0,
                total_tokens,
                request_count,
                request_id: job_id,
            };
            if let Ok((true, _)) = db.upsert_deepseek_event(&event) {
                inserted += 1;
            }
        }

        if cost_usd > 0.0 {
            let cost_event = DeepSeekCostEvent {
                event_key: format!("cost:{event_key}"),
                source: "claude_delegate".into(),
                occurred_at,
                model,
                wallet_type: "delegate".into(),
                cost: cost_usd,
                currency: "USD".into(),
            };
            let _ = db.upsert_deepseek_cost(&cost_event);
        }
    }

    inserted
}

pub async fn fetch(
    client: &Client,
    db: &Database,
    settings: &AppSettings,
    proxy_running: bool,
) -> DeepSeekData {
    let _ = sync_claude_deepseek_delegate(db);
    if settings.deepseek_include_opencode {
        let _ = sync_opencode_deepseek(db);
    }

    let now = Local::now();
    let (current_week, last_30_days) = db
        .query_deepseek_summaries(now, settings.deepseek_include_opencode)
        .unwrap_or_else(|_| {
            let empty = crate::models::DeepSeekPeriodSummary {
                period_start: now.to_rfc3339(),
                period_end: now.to_rfc3339(),
                totals: Default::default(),
                by_model: Vec::new(),
                cost_total: None,
                cost_currency: None,
            };
            (empty.clone(), empty)
        });

    let api_key = db.get_secret(SECRET_KEY_NAME).ok().flatten();
    let has_api_key = api_key.as_ref().is_some_and(|k| !k.is_empty());
    let proxy_url = format!("http://127.0.0.1:{}", settings.deepseek_proxy_port);

    let mut balance: Option<DeepSeekBalance> = None;
    let mut raw_error: Option<String> = None;
    let mut status_message: Option<String> = None;

    let status = if let Some(ref key) = api_key {
        match fetch_balance(client, key).await {
            Ok(bal) => {
                balance = Some(bal);
                ConnectionStatus::Connected
            }
            Err((err_status, err_msg)) => {
                raw_error = Some(err_msg.clone());
                status_message = Some(err_msg);
                err_status
            }
        }
    } else if proxy_running || db.count_deepseek_events(settings.deepseek_include_opencode) > 0 {
        ConnectionStatus::LocalOnly
    } else {
        status_message = Some(
            "Configure o proxy local, importe CSVs oficiais (amount/cost) ou adicione sua API Key."
                .into(),
        );
        ConnectionStatus::Unconfigured
    };

    let has_delegate = claude_delegate_usage_path().is_some_and(|p| p.exists());
    let capture_note = if has_delegate && proxy_running {
        format!(
            "Sincronização automática ativa (Claude deepseek-delegate + proxy {proxy_url} + CSVs)."
        )
    } else if has_delegate {
        "Sincronização automática ativa via ~/.claude/deepseek-delegate/usage.jsonl (reconciliado com CSVs).".into()
    } else if proxy_running && settings.deepseek_include_opencode {
        format!(
            "Captura local ativa (proxy {proxy_url} + OpenCode + CSVs). Contabiliza apenas chamadas capturadas localmente ou importadas."
        )
    } else if proxy_running {
        format!(
            "Proxy local ativo em {proxy_url}. Contabiliza chamadas roteadas pelo proxy e CSVs oficiais importados (amount/cost)."
        )
    } else if settings.deepseek_include_opencode {
        "Contabiliza CSVs importados e sessões locais do OpenCode (API DeepSeek não expõe histórico retroativo).".into()
    } else {
        "A API DeepSeek não expõe histórico retroativo de tokens. Ative o proxy local ou importe os CSVs oficiais (amount/cost).".into()
    };

    DeepSeekData {
        status,
        status_message,
        current_week,
        last_30_days,
        balance,
        has_api_key,
        proxy_enabled: settings.deepseek_proxy_enabled,
        proxy_running,
        proxy_url,
        include_opencode: settings.deepseek_include_opencode,
        capture_note,
        last_updated: Some(now.to_rfc3339()),
        raw_error,
    }
}

/// Imports CSV files exported from the DeepSeek platform console:
/// 1. Official `amount-*.csv` (long format: `start_time_iso,model,type,price,amount,...`)
/// 2. Official `cost-*.csv` (`start_time_iso,model,wallet_type,cost,currency,...`)
/// 3. Generic wide CSV fallback (`timestamp,model,prompt_tokens,completion_tokens,cache_hit_tokens,total_tokens`)
///
/// Re-importing the same or overlapping date ranges deduplicates cleanly and updates partial-day totals.
pub fn import_csv_content(db: &Database, csv_text: &str) -> Result<CsvImportResult, String> {
    let cleaned = csv_text.trim_start_matches('\u{feff}');
    let mut lines = cleaned.lines().filter(|l| !l.trim().is_empty());
    let Some(header_line) = lines.next() else {
        return Err("Arquivo CSV vazio.".into());
    };

    let delimiter = if header_line.matches(';').count() > header_line.matches(',').count() {
        ';'
    } else {
        ','
    };

    let headers: Vec<String> = split_csv_line(header_line, delimiter)
        .into_iter()
        .map(|h| h.trim().trim_matches('"').to_ascii_lowercase())
        .collect();

    let find_exact = |name: &str| -> Option<usize> { headers.iter().position(|h| h == name) };
    let find_col = |candidates: &[&str]| -> Option<usize> {
        headers
            .iter()
            .position(|h| candidates.iter().any(|c| h == c || h.contains(c)))
    };

    let remaining_lines: Vec<&str> = lines.collect();

    // Format 1: Official DeepSeek `amount-*.csv` (tall format with `type` + `amount`)
    if let (Some(col_type), Some(col_amount)) = (find_exact("type"), find_exact("amount")) {
        let col_time = find_exact("start_time_iso")
            .or_else(|| find_col(&["start_time", "time", "date", "timestamp"]));
        if let Some(col_time) = col_time {
            return import_deepseek_amount_csv(
                db,
                &remaining_lines,
                delimiter,
                col_time,
                find_exact("model").or_else(|| find_exact("name")),
                find_exact("api_key").or_else(|| find_exact("api_key_name")),
                find_exact("project_id"),
                col_type,
                col_amount,
            );
        }
    }

    // Format 2: Official DeepSeek `cost-*.csv` (`cost` + `currency`)
    if let (Some(col_cost), Some(col_currency)) = (find_exact("cost"), find_exact("currency")) {
        let col_time = find_exact("start_time_iso")
            .or_else(|| find_col(&["start_time", "time", "date", "timestamp"]));
        if let Some(col_time) = col_time {
            return import_deepseek_cost_csv(
                db,
                &remaining_lines,
                delimiter,
                col_time,
                find_exact("model").or_else(|| find_exact("name")),
                find_exact("wallet_type"),
                col_cost,
                col_currency,
            );
        }
    }

    // Format 3: Generic wide CSV fallback
    import_generic_wide_csv(db, &remaining_lines, delimiter, &headers)
}

#[derive(Default)]
struct AmountBucket {
    input_tokens: i64,
    output_tokens: i64,
    cache_read_tokens: i64,
    cache_write_tokens: i64,
    request_count: i64,
}

#[allow(clippy::too_many_arguments)]
fn import_deepseek_amount_csv(
    db: &Database,
    lines: &[&str],
    delimiter: char,
    col_time: usize,
    col_model: Option<usize>,
    col_api_key: Option<usize>,
    col_project: Option<usize>,
    col_type: usize,
    col_amount: usize,
) -> Result<CsvImportResult, String> {
    let mut buckets: HashMap<(i64, String, String, String), AmountBucket> = HashMap::new();
    let mut invalid_rows = 0usize;

    for line in lines {
        let cols = split_csv_line(line, delimiter);
        let get_str = |idx: usize| -> String {
            cols.get(idx)
                .map(|s| s.trim().trim_matches('"').to_string())
                .unwrap_or_default()
        };

        let raw_time = get_str(col_time);
        let Some(occurred_at) = parse_flexible_timestamp(&raw_time) else {
            invalid_rows += 1;
            continue;
        };

        let metric_type = get_str(col_type).to_ascii_lowercase();
        let amount = get_str(col_amount)
            .replace(',', "")
            .replace(' ', "")
            .parse::<f64>()
            .map(|v| v.round() as i64)
            .unwrap_or(0);

        if amount <= 0 {
            continue;
        }

        // Skip non-token billing items (e.g. `function_call`) cleanly
        let is_known_metric = matches!(
            metric_type.as_str(),
            "input_cache_miss_tokens"
                | "prompt_cache_miss_tokens"
                | "input_tokens"
                | "prompt_tokens"
                | "input_cache_hit_tokens"
                | "prompt_cache_hit_tokens"
                | "cache_hit_tokens"
                | "cache_read_tokens"
                | "cache_write_tokens"
                | "cache_creation_input_tokens"
                | "output_tokens"
                | "completion_tokens"
                | "request_count"
                | "requests"
        );
        if !is_known_metric {
            continue;
        }

        let model = col_model
            .map(get_str)
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "deepseek".into());
        let api_key_scope = col_api_key.map(get_str).unwrap_or_default();
        let project_scope = col_project.map(get_str).unwrap_or_default();

        let entry = buckets
            .entry((occurred_at, model, api_key_scope, project_scope))
            .or_default();

        match metric_type.as_str() {
            "input_cache_miss_tokens" | "prompt_cache_miss_tokens" | "input_tokens" | "prompt_tokens" => {
                entry.input_tokens += amount;
            }
            "input_cache_hit_tokens" | "prompt_cache_hit_tokens" | "cache_hit_tokens" | "cache_read_tokens" => {
                entry.cache_read_tokens += amount;
            }
            "cache_write_tokens" | "cache_creation_input_tokens" => {
                entry.cache_write_tokens += amount;
            }
            "output_tokens" | "completion_tokens" => {
                entry.output_tokens += amount;
            }
            "request_count" | "requests" => {
                entry.request_count += amount;
            }
            _ => {}
        }
    }

    let mut imported = 0usize;
    let mut updated = 0usize;
    let mut skipped_duplicates = 0usize;

    for ((occurred_at, model, api_key_scope, project_scope), b) in buckets {
        let total = b.input_tokens + b.output_tokens + b.cache_read_tokens + b.cache_write_tokens;
        if total <= 0 && b.request_count <= 0 {
            continue;
        }

        // Deterministic key per (day, model, api_key, project): re-importing overlapping dates
        // updates partial days via MAX(...) without duplicating rows!
        let mut hasher = Sha256::new();
        hasher.update(format!("{occurred_at}|{model}|{api_key_scope}|{project_scope}"));
        let key = format!("csv:ds-amount:{}", hex::encode(hasher.finalize()));

        let ev = DeepSeekUsageEvent {
            event_key: key,
            source: "csv".into(),
            occurred_at,
            model,
            input_tokens: b.input_tokens,
            output_tokens: b.output_tokens,
            cache_read_tokens: b.cache_read_tokens,
            cache_write_tokens: b.cache_write_tokens,
            total_tokens: total,
            request_count: if b.request_count > 0 { b.request_count } else { 1 },
            request_id: None,
        };

        match db.upsert_deepseek_event(&ev) {
            Ok((true, _)) => imported += 1,
            Ok((false, true)) => updated += 1,
            Ok((false, false)) => skipped_duplicates += 1,
            Err(_) => invalid_rows += 1,
        }
    }

    Ok(CsvImportResult {
        kind: "amount".into(),
        imported,
        updated,
        skipped_duplicates,
        invalid_rows,
    })
}

#[allow(clippy::too_many_arguments)]
fn import_deepseek_cost_csv(
    db: &Database,
    lines: &[&str],
    delimiter: char,
    col_time: usize,
    col_model: Option<usize>,
    col_wallet: Option<usize>,
    col_cost: usize,
    col_currency: usize,
) -> Result<CsvImportResult, String> {
    let mut buckets: HashMap<(i64, String, String, String), f64> = HashMap::new();
    let mut invalid_rows = 0usize;

    for line in lines {
        let cols = split_csv_line(line, delimiter);
        let get_str = |idx: usize| -> String {
            cols.get(idx)
                .map(|s| s.trim().trim_matches('"').to_string())
                .unwrap_or_default()
        };

        let raw_time = get_str(col_time);
        let Some(occurred_at) = parse_flexible_timestamp(&raw_time) else {
            invalid_rows += 1;
            continue;
        };

        let cost_val = get_str(col_cost)
            .replace(',', ".")
            .parse::<f64>()
            .unwrap_or(0.0);
        if cost_val <= 0.0 {
            continue;
        }

        let model = col_model
            .map(get_str)
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "deepseek".into());
        let wallet = col_wallet
            .map(get_str)
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "Paid".into());
        let currency = {
            let c = get_str(col_currency);
            if c.is_empty() {
                "USD".into()
            } else {
                c.to_ascii_uppercase()
            }
        };

        *buckets
            .entry((occurred_at, model, wallet, currency))
            .or_insert(0.0) += cost_val;
    }

    let mut imported = 0usize;
    let mut updated = 0usize;
    let mut skipped_duplicates = 0usize;

    for ((occurred_at, model, wallet_type, currency), cost) in buckets {
        let mut hasher = Sha256::new();
        hasher.update(format!("{occurred_at}|{model}|{wallet_type}|{currency}"));
        let key = format!("csv:ds-cost:{}", hex::encode(hasher.finalize()));

        let ev = DeepSeekCostEvent {
            event_key: key,
            source: "csv".into(),
            occurred_at,
            model,
            wallet_type,
            cost,
            currency,
        };

        match db.upsert_deepseek_cost(&ev) {
            Ok((true, _)) => imported += 1,
            Ok((false, true)) => updated += 1,
            Ok((false, false)) => skipped_duplicates += 1,
            Err(_) => invalid_rows += 1,
        }
    }

    Ok(CsvImportResult {
        kind: "cost".into(),
        imported,
        updated,
        skipped_duplicates,
        invalid_rows,
    })
}

fn import_generic_wide_csv(
    db: &Database,
    lines: &[&str],
    delimiter: char,
    headers: &[String],
) -> Result<CsvImportResult, String> {
    let find_col = |candidates: &[&str]| -> Option<usize> {
        headers
            .iter()
            .position(|h| candidates.iter().any(|c| h == c || h.contains(c)))
    };

    let col_time = find_col(&["time", "date", "timestamp", "created"]);
    let col_model = find_col(&["model"]);
    let col_input = find_col(&["prompt_tokens", "input_tokens", "input", "prompt"]);
    let col_output = find_col(&["completion_tokens", "output_tokens", "output", "completion"]);
    let col_cache = find_col(&["cache_hit", "cache_read", "cache_tokens", "cache"]);
    let col_total = find_col(&["total_tokens", "total"]);

    if col_time.is_none() || (col_total.is_none() && col_input.is_none() && col_output.is_none()) {
        return Err(
            "Cabeçalhos CSV não reconhecidos. Use os arquivos oficiais do DeepSeek (amount-*.csv / cost-*.csv) ou CSV com colunas de data/hora e tokens."
                .into(),
        );
    }

    let mut imported = 0usize;
    let mut updated = 0usize;
    let mut skipped_duplicates = 0usize;
    let mut invalid_rows = 0usize;

    for line in lines {
        let cols = split_csv_line(line, delimiter);
        let get_str = |idx: Option<usize>| -> String {
            idx.and_then(|i| cols.get(i))
                .map(|s| s.trim().trim_matches('"').to_string())
                .unwrap_or_default()
        };
        let get_i64 = |idx: Option<usize>| -> i64 {
            get_str(idx)
                .replace(',', "")
                .replace(' ', "")
                .parse::<i64>()
                .unwrap_or(0)
        };

        let raw_time = get_str(col_time);
        let Some(occurred_at) = parse_flexible_timestamp(&raw_time) else {
            invalid_rows += 1;
            continue;
        };

        let model = {
            let m = get_str(col_model);
            if m.is_empty() {
                "deepseek-chat".into()
            } else {
                m
            }
        };

        let input = get_i64(col_input);
        let output = get_i64(col_output);
        let cache = get_i64(col_cache);
        let total = {
            let t = get_i64(col_total);
            if t > 0 {
                t
            } else {
                input + output + cache
            }
        };

        if total <= 0 {
            invalid_rows += 1;
            continue;
        }

        let mut stable_hasher = Sha256::new();
        stable_hasher.update(format!("{occurred_at}|{model}|{input}|{output}|{cache}|{total}"));
        let key = format!("csv:{}", hex::encode(stable_hasher.finalize()));

        let ev = DeepSeekUsageEvent {
            event_key: key,
            source: "csv".into(),
            occurred_at,
            model,
            input_tokens: input,
            output_tokens: output,
            cache_read_tokens: cache,
            cache_write_tokens: 0,
            total_tokens: total,
            request_count: 1,
            request_id: None,
        };

        match db.upsert_deepseek_event(&ev) {
            Ok((true, _)) => imported += 1,
            Ok((false, true)) => updated += 1,
            Ok((false, false)) => skipped_duplicates += 1,
            Err(_) => invalid_rows += 1,
        }
    }

    Ok(CsvImportResult {
        kind: "generic".into(),
        imported,
        updated,
        skipped_duplicates,
        invalid_rows,
    })
}

fn split_csv_line(line: &str, delimiter: char) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut in_quotes = false;
    for ch in line.chars() {
        if ch == '"' {
            in_quotes = !in_quotes;
        } else if ch == delimiter && !in_quotes {
            out.push(std::mem::take(&mut cur));
        } else {
            cur.push(ch);
        }
    }
    out.push(cur);
    out
}

fn parse_flexible_timestamp(raw: &str) -> Option<i64> {
    let s = raw.trim();
    if let Ok(dt) = DateTime::parse_from_rfc3339(s) {
        return Some(dt.timestamp());
    }
    for fmt in [
        "%Y-%m-%d %H:%M:%S",
        "%Y/%m/%d %H:%M:%S",
        "%Y-%m-%d %H:%M",
        "%d/%m/%Y %H:%M:%S",
        "%d/%m/%Y %H:%M",
    ] {
        if let Ok(ndt) = NaiveDateTime::parse_from_str(s, fmt) {
            return Local
                .from_local_datetime(&ndt)
                .earliest()
                .map(|dt| dt.timestamp())
                .or_else(|| Some(Utc.from_utc_datetime(&ndt).timestamp()));
        }
    }
    for fmt in ["%Y-%m-%d", "%Y/%m/%d", "%d/%m/%Y"] {
        if let Ok(nd) = NaiveDate::parse_from_str(s, fmt) {
            let ndt = nd.and_hms_opt(12, 0, 0)?;
            return Local
                .from_local_datetime(&ndt)
                .earliest()
                .map(|dt| dt.timestamp());
        }
    }
    if let Ok(num) = s.parse::<i64>() {
        return Some(if num > 1_000_000_000_000 {
            num / 1000
        } else {
            num
        });
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn csv_import_deduplicates_generic_rows() {
        let db = Database::open_in_memory().unwrap();
        let csv = "\
timestamp,model,prompt_tokens,completion_tokens,cache_hit_tokens,total_tokens
2026-12-16 10:00:00,deepseek-chat,1000,400,200,1600
2026-12-16 10:05:00,deepseek-reasoner,2500,900,0,3400
";
        let first = import_csv_content(&db, csv).unwrap();
        assert_eq!(first.kind, "generic");
        assert_eq!(first.imported, 2);
        assert_eq!(first.skipped_duplicates, 0);

        let second = import_csv_content(&db, csv).unwrap();
        assert_eq!(second.imported, 0);
        assert_eq!(second.skipped_duplicates, 2);
    }

    #[test]
    fn imports_official_deepseek_amount_csv_with_multiple_price_tiers() {
        let db = Database::open_in_memory().unwrap();
        let csv = "\
user_id,start_time_iso,end_time_iso,model,name,api_key_name,api_key,type,price,amount,project_id,project_name
u1,2026-12-15T00:00:00-03:00,2026-12-16T00:00:00-03:00,deepseek-flash,deepseek-flash,KeyA,sk-1***9,input_cache_miss_tokens,0.00000015,1000,p1,Default
u1,2026-12-15T00:00:00-03:00,2026-12-16T00:00:00-03:00,deepseek-flash,deepseek-flash,KeyA,sk-1***9,input_cache_miss_tokens,0.0000003,500,p1,Default
u1,2026-12-15T00:00:00-03:00,2026-12-16T00:00:00-03:00,deepseek-flash,deepseek-flash,KeyA,sk-1***9,input_cache_hit_tokens,0.000000006,2000,p1,Default
u1,2026-12-15T00:00:00-03:00,2026-12-16T00:00:00-03:00,deepseek-flash,deepseek-flash,KeyA,sk-1***9,input_cache_hit_tokens,0.000000003,3000,p1,Default
u1,2026-12-15T00:00:00-03:00,2026-12-16T00:00:00-03:00,deepseek-flash,deepseek-flash,KeyA,sk-1***9,output_tokens,0.0000006,800,p1,Default
u1,2026-12-15T00:00:00-03:00,2026-12-16T00:00:00-03:00,deepseek-flash,deepseek-flash,KeyA,sk-1***9,request_count,,42,p1,Default
u1,2026-12-15T00:00:00-03:00,2026-12-16T00:00:00-03:00,,,KeyA,sk-1***9,function_call,,5,p1,Default
";
        let res = import_csv_content(&db, csv).unwrap();
        assert_eq!(res.kind, "amount");
        assert_eq!(res.imported, 1);
        assert_eq!(res.invalid_rows, 0);

        let now = Local.with_ymd_and_hms(2026, 12, 16, 12, 0, 0).unwrap();
        let (week, _) = db.query_deepseek_summaries(now, false).unwrap();
        assert_eq!(week.totals.input_tokens, 1500);
        assert_eq!(week.totals.cache_read_tokens, 5000);
        assert_eq!(week.totals.output_tokens, 800);
        assert_eq!(week.totals.total_tokens, 7300);
        assert_eq!(week.totals.request_count, 42);

        // Re-importing same file skips duplicates
        let dup = import_csv_content(&db, csv).unwrap();
        assert_eq!(dup.imported, 0);
        assert_eq!(dup.updated, 0);
        assert_eq!(dup.skipped_duplicates, 1);

        // Importing a later export with higher counts for the same day updates cleanly without duplicating
        let updated_csv = csv.replace(",800,", ",1200,");
        let upd = import_csv_content(&db, &updated_csv).unwrap();
        assert_eq!(upd.imported, 0);
        assert_eq!(upd.updated, 1);
        let (week2, _) = db.query_deepseek_summaries(now, false).unwrap();
        assert_eq!(week2.totals.output_tokens, 1200);
        assert_eq!(week2.totals.total_tokens, 7700);
    }

    #[test]
    fn imports_official_deepseek_cost_csv_and_aggregates_period() {
        let db = Database::open_in_memory().unwrap();
        let csv = "\
user_id,start_time_iso,end_time_iso,model,name,wallet_type,cost,currency
u1,2026-12-14T00:00:00-03:00,2026-12-15T00:00:00-03:00,deepseek-flash,deepseek-flash,Paid,1.2500,USD
u1,2026-12-15T00:00:00-03:00,2026-12-16T00:00:00-03:00,deepseek-flash,deepseek-flash,Paid,0.7500,USD
";
        let res = import_csv_content(&db, csv).unwrap();
        assert_eq!(res.kind, "cost");
        assert_eq!(res.imported, 2);

        let now = Local.with_ymd_and_hms(2026, 12, 16, 12, 0, 0).unwrap();
        let (week, rolling) = db.query_deepseek_summaries(now, false).unwrap();
        assert!((week.cost_total.unwrap() - 2.0).abs() < 1e-6);
        assert_eq!(week.cost_currency.as_deref(), Some("USD"));
        assert!((rolling.cost_total.unwrap() - 2.0).abs() < 1e-6);

        let dup = import_csv_content(&db, csv).unwrap();
        assert_eq!(dup.imported, 0);
        assert_eq!(dup.skipped_duplicates, 2);
    }

    #[test]
    fn syncs_claude_deepseek_delegate_jsonl_with_exact_tokens_and_cost() {
        let db = Database::open_in_memory().unwrap();
        let tmp_path = std::env::temp_dir().join(format!(
            "ai_usage_monitor_delegate_test_{}.jsonl",
            std::process::id()
        ));
        let content = "\
{\"ts\":\"2026-12-20T14:00:00.000Z\",\"tool\":\"ping\",\"model\":\"deepseek-flash\",\"api_model\":\"deepseek-flash\",\"prompt_tokens\":36,\"completion_tokens\":13,\"cost_usd\":0.0000132}
{\"ts\":\"2026-12-20T14:04:16.048Z\",\"tool\":\"delegate_task\",\"job_id\":\"j-20261220135855-18fdb6eb\",\"model\":\"deepseek-flash\",\"api_model\":\"deepseek-flash\",\"steps\":60,\"prompt_tokens\":7360127,\"completion_tokens\":65784,\"cache_hit_tokens\":7084672,\"cache_miss_tokens\":107276,\"reasoning_tokens\":38946,\"cost_usd\":0.101967}
";
        std::fs::write(&tmp_path, content).unwrap();

        let inserted1 = sync_claude_deepseek_delegate_from_path(&db, &tmp_path);
        assert_eq!(inserted1, 2);

        // Re-syncing the same file must be 100% idempotent
        let inserted2 = sync_claude_deepseek_delegate_from_path(&db, &tmp_path);
        assert_eq!(inserted2, 0);

        let _ = std::fs::remove_file(&tmp_path);

        let now = Local.with_ymd_and_hms(2026, 12, 20, 15, 0, 0).unwrap();
        let (week, rolling) = db.query_deepseek_summaries(now, false).unwrap();
        assert_eq!(week.totals.input_tokens, 36 + (7_360_127 - 7_084_672));
        assert_eq!(week.totals.output_tokens, 13 + 65_784);
        assert_eq!(week.totals.cache_read_tokens, 7_084_672);
        assert_eq!(week.totals.total_tokens, 49 + 7_425_911);
        assert_eq!(week.totals.request_count, 1 + 60);
        assert!((week.cost_total.unwrap() - 0.1019802).abs() < 1e-6);
        assert_eq!(week.cost_currency.as_deref(), Some("USD"));
        assert_eq!(rolling.totals.total_tokens, week.totals.total_tokens);
    }
}
