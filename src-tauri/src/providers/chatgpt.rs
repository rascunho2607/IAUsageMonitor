//! ChatGPT Pro / Plus / Team integration via existing local Codex CLI OAuth session
//! (`~/.codex/auth.json`) and `https://chatgpt.com/backend-api/wham/usage`.
//!
//! Note on endpoint stability:
//! `chatgpt.com/backend-api/wham/usage` is an internal backend endpoint used by official
//! OpenAI clients (Codex CLI / ChatGPT desktop). It is isolated here so any schema change
//! degrades gracefully without affecting other providers.

use crate::models::{
    AppSettings, BreakdownItem, ConnectionStatus, IntegrationDiagnostic, QuotaWindow,
    SubscriptionProviderData,
};
use chrono::{DateTime, Local, Utc};
use reqwest::Client;
use serde::Deserialize;
use std::collections::HashMap;
use std::path::PathBuf;

pub const ENDPOINT: &str = "https://chatgpt.com/backend-api/wham/usage";
const OAUTH_TOKEN_URL: &str = "https://auth.openai.com/oauth/token";
const CODEX_CLIENT_ID: &str = "app_EMoamEEZ73f0CkXaXp7hrann";

#[derive(Debug, Deserialize)]
struct CodexAuthFile {
    #[serde(default)]
    tokens: Option<CodexTokens>,
}

#[derive(Debug, Deserialize)]
struct CodexTokens {
    access_token: Option<String>,
    refresh_token: Option<String>,
    account_id: Option<String>,
}

#[derive(Debug, Deserialize)]
struct OAuthRefreshResponse {
    access_token: String,
}

#[derive(Debug, Deserialize)]
struct WhamUsageResponse {
    plan_type: Option<String>,
    rate_limit: Option<WhamRateLimit>,
    spend_control: Option<WhamSpendControl>,
    model_usage: Option<HashMap<String, WhamModelUsage>>,
}

#[derive(Debug, Deserialize)]
struct WhamRateLimit {
    primary_window: Option<WhamWindow>,
    secondary_window: Option<WhamWindow>,
}

#[derive(Debug, Deserialize)]
struct WhamWindow {
    used_percent: Option<f64>,
    limit_window_seconds: Option<i64>,
    reset_after_seconds: Option<i64>,
    reset_at: Option<i64>,
}

#[derive(Debug, Deserialize)]
struct WhamSpendControl {
    individual_limit: Option<WhamSpendLimit>,
}

#[derive(Debug, Deserialize)]
struct WhamSpendLimit {
    used_percent: Option<f64>,
    reset_at: Option<i64>,
}

#[derive(Debug, Deserialize)]
struct WhamModelUsage {
    available: Option<bool>,
    available_at: Option<String>,
}

pub fn resolve_auth_path(settings: &AppSettings) -> PathBuf {
    if !settings.chatgpt_auth_path.trim().is_empty() {
        return PathBuf::from(settings.chatgpt_auth_path.trim());
    }
    dirs::home_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join(".codex")
        .join("auth.json")
}

pub fn diagnostic(
    settings: &AppSettings,
    current: &SubscriptionProviderData,
) -> IntegrationDiagnostic {
    let path = resolve_auth_path(settings);
    let detected = path.exists();
    IntegrationDiagnostic {
        id: "chatgpt".into(),
        name: "ChatGPT Pro".into(),
        status: current.status.clone(),
        auth_source: path.display().to_string(),
        auth_detected: detected,
        endpoint: ENDPOINT.into(),
        notes: "Consulta a sessão OAuth local do Codex CLI (~/.codex/auth.json). Respeita apenas as janelas efetivamente retornadas pelo plano atual.".into(),
        last_sync: current.last_updated.clone(),
        last_error: current.raw_error.clone(),
    }
}

fn format_plan_label(plan_type: Option<&str>) -> Option<String> {
    let raw = plan_type?.trim();
    if raw.is_empty() {
        return None;
    }
    let label = match raw.to_ascii_lowercase().as_str() {
        "pro" => "Pro",
        "plus" => "Plus",
        "team" => "Team",
        "enterprise" => "Enterprise",
        "free" => "Free",
        other => return Some(other.to_string()),
    };
    Some(label.to_string())
}

fn epoch_to_rfc3339(ts: Option<i64>) -> Option<String> {
    let secs = ts?;
    DateTime::<Utc>::from_timestamp(secs, 0).map(|dt| dt.to_rfc3339())
}

fn classify_window(win: &WhamWindow) -> (String, String) {
    match win.limit_window_seconds {
        Some(secs) if (14_400..=21_600).contains(&secs) => {
            ("Janela 5h".into(), "five_hour".into())
        }
        Some(secs) if secs >= 500_000 => ("Limite semanal".into(), "weekly".into()),
        Some(secs) if (80_000..=90_000).contains(&secs) => {
            ("Janela 24h".into(), "daily".into())
        }
        Some(secs) if secs > 0 => {
            let hours = (secs as f64 / 3600.0).round() as i64;
            if hours >= 24 {
                let days = (hours as f64 / 24.0).round() as i64;
                (format!("Janela {days}d"), "custom".into())
            } else {
                (format!("Janela {hours}h"), "custom".into())
            }
        }
        _ => ("Limite de uso".into(), "custom".into()),
    }
}

async fn try_refresh_token(client: &Client, refresh_token: &str) -> Option<String> {
    let resp = client
        .post(OAUTH_TOKEN_URL)
        .form(&[
            ("grant_type", "refresh_token"),
            ("client_id", CODEX_CLIENT_ID),
            ("refresh_token", refresh_token),
        ])
        .send()
        .await
        .ok()?;
    if !resp.status().is_success() {
        return None;
    }
    let parsed: OAuthRefreshResponse = resp.json().await.ok()?;
    Some(parsed.access_token)
}

async fn query_wham(
    client: &Client,
    token: &str,
    account_id: Option<&str>,
) -> Result<reqwest::Response, reqwest::Error> {
    let mut req = client
        .get(ENDPOINT)
        .header("Authorization", format!("Bearer {token}"))
        .header("Accept", "application/json")
        .header("User-Agent", "codex-cli/0.1.0");
    if let Some(acc) = account_id {
        if !acc.is_empty() {
            req = req.header("ChatGPT-Account-Id", acc);
        }
    }
    req.send().await
}

pub async fn fetch(client: &Client, settings: &AppSettings) -> SubscriptionProviderData {
    let auth_path = resolve_auth_path(settings);
    let source_desc = "Sessão OAuth local (Codex CLI)".to_string();

    let base_error = |status: ConnectionStatus, msg: &str, raw: Option<String>| {
        SubscriptionProviderData {
            id: "chatgpt".into(),
            name: "ChatGPT Pro".into(),
            plan_label: None,
            status,
            status_message: Some(msg.into()),
            source_description: source_desc.clone(),
            primary_window: None,
            weekly_window: None,
            extra_windows: Vec::new(),
            breakdown: Vec::new(),
            last_updated: None,
            stale: false,
            raw_error: raw,
        }
    };

    if !auth_path.exists() {
        return base_error(
            ConnectionStatus::Unconfigured,
            "Sessão local não encontrada (~/.codex/auth.json).",
            Some(format!("Arquivo ausente: {}", auth_path.display())),
        );
    }

    let content = match std::fs::read_to_string(&auth_path) {
        Ok(c) => c,
        Err(e) => {
            return base_error(
                ConnectionStatus::Error,
                "Não foi possível ler as credenciais locais.",
                Some(e.to_string()),
            );
        }
    };

    let parsed_auth: CodexAuthFile = match serde_json::from_str(&content) {
        Ok(a) => a,
        Err(e) => {
            return base_error(
                ConnectionStatus::Error,
                "Formato inválido em ~/.codex/auth.json.",
                Some(e.to_string()),
            );
        }
    };

    let Some(tokens) = parsed_auth.tokens else {
        return base_error(
            ConnectionStatus::Unconfigured,
            "Sessão OAuth ChatGPT ausente em auth.json.",
            None,
        );
    };

    let Some(mut access_token) = tokens.access_token.filter(|t| !t.trim().is_empty()) else {
        return base_error(
            ConnectionStatus::Unconfigured,
            "Token de acesso ChatGPT ausente.",
            None,
        );
    };

    let account_id = tokens.account_id.as_deref();

    let mut resp = match query_wham(client, &access_token, account_id).await {
        Ok(r) => r,
        Err(e) => {
            return base_error(
                ConnectionStatus::Unavailable,
                "Serviço temporariamente inacessível.",
                Some(e.to_string()),
            );
        }
    };

    // If access token expired (401), try refreshing via refresh_token without modifying local files
    if resp.status().as_u16() == 401 {
        if let Some(ref rt) = tokens.refresh_token {
            if let Some(new_tok) = try_refresh_token(client, rt).await {
                access_token = new_tok;
                if let Ok(retry_resp) = query_wham(client, &access_token, account_id).await {
                    resp = retry_resp;
                }
            }
        }
    }

    let status_code = resp.status();
    if status_code.as_u16() == 401 || status_code.as_u16() == 403 {
        return base_error(
            ConnectionStatus::Expired,
            "Sessão expirada. Reautentique com codex login.",
            Some(format!("HTTP {}", status_code.as_u16())),
        );
    }

    if status_code.as_u16() == 429 {
        return base_error(
            ConnectionStatus::Unavailable,
            "Limite de consultas atingido. Tentando novamente no próximo ciclo.",
            Some("HTTP 429".into()),
        );
    }

    if !status_code.is_success() {
        return base_error(
            ConnectionStatus::Unavailable,
            "Endpoint de uso retornou erro inesperado.",
            Some(format!("HTTP {}", status_code.as_u16())),
        );
    }

    let body: WhamUsageResponse = match resp.json().await {
        Ok(b) => b,
        Err(e) => {
            return base_error(
                ConnectionStatus::Error,
                "Resposta do endpoint em formato inesperado.",
                Some(e.to_string()),
            );
        }
    };

    let mut primary_window: Option<QuotaWindow> = None;
    let mut weekly_window: Option<QuotaWindow> = None;
    let mut extra_windows: Vec<QuotaWindow> = Vec::new();

    if let Some(rl) = &body.rate_limit {
        for win in [&rl.primary_window, &rl.secondary_window]
            .into_iter()
            .flatten()
        {
            if let Some(used) = win.used_percent {
                let (label, kind) = classify_window(win);
                let qw = QuotaWindow::available_window(
                    label,
                    kind.clone(),
                    used,
                    epoch_to_rfc3339(win.reset_at),
                    win.reset_after_seconds,
                );
                if kind == "weekly" && weekly_window.is_none() {
                    weekly_window = Some(qw);
                } else if kind == "five_hour" && primary_window.is_none() {
                    primary_window = Some(qw);
                } else if primary_window.is_none() && kind != "weekly" {
                    primary_window = Some(qw);
                } else {
                    extra_windows.push(qw);
                }
            }
        }
    }

    // Fallback to spend_control.individual_limit if rate_limit didn't provide a weekly window
    if weekly_window.is_none() {
        if let Some(ind) = body
            .spend_control
            .as_ref()
            .and_then(|s| s.individual_limit.as_ref())
        {
            if let Some(used) = ind.used_percent {
                weekly_window = Some(QuotaWindow::available_window(
                    "Limite semanal",
                    "weekly",
                    used,
                    epoch_to_rfc3339(ind.reset_at),
                    None,
                ));
            }
        }
    }

    // If neither window was present in the payload, explicitly show unavailable rather than faking 0%
    if primary_window.is_none() && weekly_window.is_none() {
        weekly_window = Some(QuotaWindow::unavailable(
            "Limite semanal",
            "weekly",
            "Limite não retornado pela API para este plano",
        ));
    }

    let mut breakdown = Vec::new();
    if let Some(models) = body.model_usage {
        let mut keys: Vec<_> = models.into_iter().collect();
        keys.sort_by(|a, b| a.0.cmp(&b.0));
        for (model_name, info) in keys {
            let state = match info.available {
                Some(true) => "Disponível".to_string(),
                Some(false) => "Limite atingido".to_string(),
                None => "Indisponível".to_string(),
            };
            breakdown.push(BreakdownItem {
                label: model_name,
                used_percent: None,
                detail: Some(match info.available_at {
                    Some(ts) if info.available == Some(false) => format!("{state} · {ts}"),
                    _ => state,
                }),
            });
        }
    }

    SubscriptionProviderData {
        id: "chatgpt".into(),
        name: "ChatGPT Pro".into(),
        plan_label: format_plan_label(body.plan_type.as_deref()),
        status: ConnectionStatus::Connected,
        status_message: None,
        source_description: source_desc,
        primary_window,
        weekly_window,
        extra_windows,
        breakdown,
        last_updated: Some(Local::now().to_rfc3339()),
        stale: false,
        raw_error: None,
    }
}
