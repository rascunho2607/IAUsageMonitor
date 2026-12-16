//! Claude Pro integration via existing local Claude Code OAuth session
//! (`~/.claude/.credentials.json`) and `https://api.anthropic.com/api/oauth/usage`.
//!
//! Note on endpoint stability:
//! `/api/oauth/usage` requires the `anthropic-beta: oauth-2025-04-20` header and enforces
//! strict polling limits (HTTP 429). The default 5-minute refresh interval avoids throttling.

use crate::models::{
    AppSettings, BreakdownItem, ConnectionStatus, IntegrationDiagnostic, QuotaWindow,
    SubscriptionProviderData,
};
use chrono::{Local, Utc};
use reqwest::Client;
use serde::Deserialize;
use std::path::PathBuf;

pub const ENDPOINT: &str = "https://api.anthropic.com/api/oauth/usage";

#[derive(Debug, Deserialize)]
struct ClaudeCredentialsFile {
    #[serde(rename = "claudeAiOauth")]
    claude_ai_oauth: Option<ClaudeOAuth>,
}

#[derive(Debug, Deserialize)]
struct ClaudeOAuth {
    #[serde(rename = "accessToken")]
    access_token: Option<String>,
    #[serde(rename = "expiresAt")]
    expires_at: Option<i64>,
    #[serde(rename = "subscriptionType")]
    subscription_type: Option<String>,
}

#[derive(Debug, Deserialize)]
struct ClaudeUsageResponse {
    five_hour: Option<ClaudeWindow>,
    seven_day: Option<ClaudeWindow>,
    seven_day_sonnet: Option<ClaudeWindow>,
    seven_day_opus: Option<ClaudeWindow>,
    seven_day_breakdown: Option<ClaudeBreakdown>,
}

#[derive(Debug, Deserialize)]
struct ClaudeWindow {
    utilization: Option<f64>,
    utilization_precise: Option<f64>,
    resets_at: Option<String>,
}

#[derive(Debug, Deserialize)]
struct ClaudeBreakdown {
    rows: Option<Vec<ClaudeBreakdownRow>>,
}

#[derive(Debug, Deserialize)]
struct ClaudeBreakdownRow {
    display_name: Option<String>,
    percent: Option<f64>,
    percent_of_limit: Option<f64>,
}

pub fn resolve_auth_path(settings: &AppSettings) -> PathBuf {
    if !settings.claude_auth_path.trim().is_empty() {
        return PathBuf::from(settings.claude_auth_path.trim());
    }
    dirs::home_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join(".claude")
        .join(".credentials.json")
}

pub fn diagnostic(
    settings: &AppSettings,
    current: &SubscriptionProviderData,
) -> IntegrationDiagnostic {
    let path = resolve_auth_path(settings);
    IntegrationDiagnostic {
        id: "claude".into(),
        name: "Claude Pro".into(),
        status: current.status.clone(),
        auth_source: path.display().to_string(),
        auth_detected: path.exists(),
        endpoint: ENDPOINT.into(),
        notes: "Usa o token OAuth local do Claude Code (~/.claude/.credentials.json). O endpoint possui rate limit; recomenda-se intervalo >= 5 min.".into(),
        last_sync: current.last_updated.clone(),
        last_error: current.raw_error.clone(),
    }
}

fn format_subscription(sub: Option<&str>) -> Option<String> {
    let raw = sub?.trim();
    if raw.is_empty() {
        return None;
    }
    let label = match raw.to_ascii_lowercase().as_str() {
        "pro" => "Pro",
        "max" => "Max",
        "team" => "Team",
        "enterprise" => "Enterprise",
        other => return Some(other.to_string()),
    };
    Some(label.to_string())
}

fn window_pct(w: &ClaudeWindow) -> Option<f64> {
    w.utilization_precise.or(w.utilization)
}

pub async fn fetch(client: &Client, settings: &AppSettings) -> SubscriptionProviderData {
    let auth_path = resolve_auth_path(settings);
    let source_desc = "Sessão OAuth local (Claude Code)".to_string();

    let base_error = |status: ConnectionStatus, msg: &str, raw: Option<String>| {
        SubscriptionProviderData {
            id: "claude".into(),
            name: "Claude Pro".into(),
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
            "Sessão local não encontrada (~/.claude/.credentials.json).",
            Some(format!("Arquivo ausente: {}", auth_path.display())),
        );
    }

    let content = match std::fs::read_to_string(&auth_path) {
        Ok(c) => c,
        Err(e) => {
            return base_error(
                ConnectionStatus::Error,
                "Não foi possível ler as credenciais locais do Claude.",
                Some(e.to_string()),
            );
        }
    };

    let parsed: ClaudeCredentialsFile = match serde_json::from_str(&content) {
        Ok(p) => p,
        Err(e) => {
            return base_error(
                ConnectionStatus::Error,
                "Formato inválido em .credentials.json.",
                Some(e.to_string()),
            );
        }
    };

    let Some(oauth) = parsed.claude_ai_oauth else {
        return base_error(
            ConnectionStatus::Unconfigured,
            "Credenciais OAuth Claude ausentes.",
            None,
        );
    };

    let plan_label = format_subscription(oauth.subscription_type.as_deref());

    // Check local expiry (expiresAt is in epoch ms)
    if let Some(exp_ms) = oauth.expires_at {
        if Utc::now().timestamp_millis() >= exp_ms {
            let mut err = base_error(
                ConnectionStatus::Expired,
                "Sessão expirada. Reautentique com claude login.",
                Some("Token OAuth expirado localmente".into()),
            );
            err.plan_label = plan_label;
            return err;
        }
    }

    let Some(token) = oauth.access_token.filter(|t| !t.trim().is_empty()) else {
        return base_error(
            ConnectionStatus::Unconfigured,
            "Token de acesso Claude ausente.",
            None,
        );
    };

    let resp = match client
        .get(ENDPOINT)
        .header("Authorization", format!("Bearer {token}"))
        .header("anthropic-beta", "oauth-2025-04-20")
        .header("User-Agent", "claude-code/2.1.0")
        .header("Accept", "application/json")
        .send()
        .await
    {
        Ok(r) => r,
        Err(e) => {
            return base_error(
                ConnectionStatus::Unavailable,
                "Serviço temporariamente inacessível.",
                Some(e.to_string()),
            );
        }
    };

    let status_code = resp.status();
    if status_code.as_u16() == 401 || status_code.as_u16() == 403 {
        let mut err = base_error(
            ConnectionStatus::Expired,
            "Sessão expirada ou sem permissão. Reautentique no Claude Code.",
            Some(format!("HTTP {}", status_code.as_u16())),
        );
        err.plan_label = plan_label;
        return err;
    }

    if status_code.as_u16() == 429 {
        let mut err = base_error(
            ConnectionStatus::Unavailable,
            "Limite de consultas da API — aguardando próximo ciclo.",
            Some("HTTP 429 Too Many Requests".into()),
        );
        err.plan_label = plan_label;
        return err;
    }

    if !status_code.is_success() {
        let mut err = base_error(
            ConnectionStatus::Unavailable,
            "Endpoint de uso do Claude indisponível.",
            Some(format!("HTTP {}", status_code.as_u16())),
        );
        err.plan_label = plan_label;
        return err;
    }

    let body: ClaudeUsageResponse = match resp.json().await {
        Ok(b) => b,
        Err(e) => {
            return base_error(
                ConnectionStatus::Error,
                "Resposta do endpoint em formato inesperado.",
                Some(e.to_string()),
            );
        }
    };

    let primary_window = match body.five_hour {
        Some(ref w) => match window_pct(w) {
            Some(pct) => Some(QuotaWindow::available_window(
                "Janela 5h",
                "five_hour",
                pct,
                w.resets_at.clone(),
                None,
            )),
            None => Some(QuotaWindow::unavailable(
                "Janela 5h",
                "five_hour",
                "Não disponível",
            )),
        },
        None => Some(QuotaWindow::unavailable(
            "Janela 5h",
            "five_hour",
            "Não disponível",
        )),
    };

    let weekly_window = match body.seven_day {
        Some(ref w) => match window_pct(w) {
            Some(pct) => Some(QuotaWindow::available_window(
                "Limite semanal",
                "weekly",
                pct,
                w.resets_at.clone(),
                None,
            )),
            None => Some(QuotaWindow::unavailable(
                "Limite semanal",
                "weekly",
                "Não disponível",
            )),
        },
        None => Some(QuotaWindow::unavailable(
            "Limite semanal",
            "weekly",
            "Não disponível",
        )),
    };

    let mut breakdown = Vec::new();
    if let Some(bd) = body.seven_day_breakdown {
        if let Some(rows) = bd.rows {
            for row in rows {
                let pct = row.percent_of_limit.or(row.percent);
                if let Some(name) = row.display_name {
                    if pct.unwrap_or(0.0) > 0.0 {
                        breakdown.push(BreakdownItem {
                            label: name,
                            used_percent: pct,
                            detail: row
                                .percent
                                .map(|share| format!("{share:.0}% do uso semanal")),
                        });
                    }
                }
            }
        }
    }

    if let Some(ref w) = body.seven_day_sonnet {
        if let Some(pct) = window_pct(w) {
            breakdown.push(BreakdownItem {
                label: "Sonnet (semanal)".into(),
                used_percent: Some(pct),
                detail: None,
            });
        }
    }
    if let Some(ref w) = body.seven_day_opus {
        if let Some(pct) = window_pct(w) {
            breakdown.push(BreakdownItem {
                label: "Opus (semanal)".into(),
                used_percent: Some(pct),
                detail: None,
            });
        }
    }

    SubscriptionProviderData {
        id: "claude".into(),
        name: "Claude Pro".into(),
        plan_label,
        status: ConnectionStatus::Connected,
        status_message: None,
        source_description: source_desc,
        primary_window,
        weekly_window,
        extra_windows: Vec::new(),
        breakdown,
        last_updated: Some(Local::now().to_rfc3339()),
        stale: false,
        raw_error: None,
    }
}
