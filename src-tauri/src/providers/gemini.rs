//! Gemini AI Pro integration supporting two official/sanctioned local paths:
//!
//! 1. **Antigravity CLI (`agy usage --json`)** — primary when installed (e.g. `~/.gemini/bin/agy.exe`
//!    or on `PATH`). Returns the exact 5-hour and weekly quota windows shown in "View Usage"
//!    without needing Antigravity or VS Code open.
//! 2. **Gemini CLI OAuth fallback (`~/.gemini/oauth_creds.json`)** — queries Google Cloud Code
//!    Assist (`loadCodeAssist` + `retrieveUserQuota`) when `agy` is unavailable.

use crate::models::{
    AppSettings, BreakdownItem, ConnectionStatus, IntegrationDiagnostic, QuotaWindow,
    SubscriptionProviderData,
};
use chrono::{DateTime, Local, Utc};
use reqwest::Client;
use serde::Deserialize;
use std::path::PathBuf;
use std::time::Duration;

pub const LOAD_CODE_ASSIST_ENDPOINT: &str =
    "https://cloudcode-pa.googleapis.com/v1internal:loadCodeAssist";
pub const RETRIEVE_QUOTA_ENDPOINT: &str =
    "https://cloudcode-pa.googleapis.com/v1internal:retrieveUserQuota";
const GOOGLE_TOKEN_ENDPOINT: &str = "https://oauth2.googleapis.com/token";

// --- Antigravity CLI (`agy usage --json`) schema ---

#[derive(Debug, Deserialize)]
struct AgyUsageEnvelope {
    status: Option<String>,
    response: Option<String>,
    command: Option<AgyCommand>,
}

#[derive(Debug, Deserialize)]
struct AgyCommand {
    data: Option<AgyUsageData>,
}

#[derive(Debug, Deserialize)]
struct AgyUsageData {
    groups: Option<Vec<AgyQuotaGroup>>,
}

#[derive(Debug, Deserialize)]
struct AgyQuotaGroup {
    name: Option<String>,
    buckets: Option<Vec<AgyQuotaBucket>>,
}

#[derive(Debug, Deserialize)]
struct AgyQuotaBucket {
    id: Option<String>,
    name: Option<String>,
    window: Option<String>,
    remaining_fraction: Option<f64>,
    reset_time: Option<String>,
}

// --- Gemini CLI OAuth fallback schema ---

#[derive(Debug, Deserialize)]
struct GeminiOAuthCreds {
    access_token: Option<String>,
    refresh_token: Option<String>,
    expiry_date: Option<i64>,
    client_id: Option<String>,
    client_secret: Option<String>,
}

#[derive(Debug, Deserialize)]
struct GoogleRefreshResponse {
    access_token: String,
}

#[derive(Debug, Deserialize)]
struct LoadCodeAssistResponse {
    #[serde(rename = "cloudaicompanionProject")]
    cloudaicompanion_project: Option<String>,
    #[serde(rename = "currentTier")]
    current_tier: Option<GeminiTier>,
}

#[derive(Debug, Deserialize)]
struct GeminiTier {
    name: Option<String>,
    id: Option<String>,
}

#[derive(Debug, Deserialize)]
struct RetrieveUserQuotaResponse {
    buckets: Option<Vec<GeminiQuotaBucket>>,
}

#[derive(Debug, Deserialize)]
struct GeminiQuotaBucket {
    #[serde(rename = "modelId")]
    model_id: Option<String>,
    #[serde(rename = "remainingFraction")]
    remaining_fraction: Option<f64>,
    #[serde(rename = "resetTime")]
    reset_time: Option<String>,
}

pub fn resolve_agy_binary(settings: &AppSettings) -> Option<PathBuf> {
    let custom = settings.gemini_auth_path.trim();
    if !custom.is_empty() && custom.to_ascii_lowercase().ends_with(".exe") {
        let p = PathBuf::from(custom);
        if p.exists() {
            return Some(p);
        }
    }

    if let Some(home) = dirs::home_dir() {
        let candidate = home.join(".gemini").join("bin").join("agy.exe");
        if candidate.exists() {
            return Some(candidate);
        }
        let local_bin = home.join(".local").join("bin").join("agy.exe");
        if local_bin.exists() {
            return Some(local_bin);
        }
    }

    if let Some(local_app) = dirs::data_local_dir() {
        let candidate = local_app.join("Programs").join("Antigravity").join("agy.exe");
        if candidate.exists() {
            return Some(candidate);
        }
    }

    // Check PATH
    if let Ok(path_var) = std::env::var("PATH") {
        for dir in std::env::split_paths(&path_var) {
            for bin in ["agy.exe", "agy.cmd", "agy"] {
                let candidate = dir.join(bin);
                if candidate.exists() {
                    return Some(candidate);
                }
            }
        }
    }

    None
}

pub fn resolve_auth_path(settings: &AppSettings) -> PathBuf {
    let custom = settings.gemini_auth_path.trim();
    if !custom.is_empty() && !custom.to_ascii_lowercase().ends_with(".exe") {
        return PathBuf::from(custom);
    }
    dirs::home_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join(".gemini")
        .join("oauth_creds.json")
}

pub fn diagnostic(
    settings: &AppSettings,
    current: &SubscriptionProviderData,
) -> IntegrationDiagnostic {
    if let Some(agy_bin) = resolve_agy_binary(settings) {
        return IntegrationDiagnostic {
            id: "gemini".into(),
            name: "Gemini AI Pro".into(),
            status: current.status.clone(),
            auth_source: format!("Antigravity CLI ({})", agy_bin.display()),
            auth_detected: true,
            endpoint: "agy usage --json (comando oficial)".into(),
            notes: "Consulta as cotas de 5h e semanal do seu plano diretamente via comando oficial `agy usage --json` (equivalente ao View Usage do Antigravity).".into(),
            last_sync: current.last_updated.clone(),
            last_error: current.raw_error.clone(),
        };
    }

    let path = resolve_auth_path(settings);
    IntegrationDiagnostic {
        id: "gemini".into(),
        name: "Gemini AI Pro".into(),
        status: current.status.clone(),
        auth_source: path.display().to_string(),
        auth_detected: path.exists(),
        endpoint: RETRIEVE_QUOTA_ENDPOINT.into(),
        notes: "Detecta automaticamente o Antigravity CLI (agy) ou a sessão OAuth do Gemini CLI (~/.gemini/oauth_creds.json).".into(),
        last_sync: current.last_updated.clone(),
        last_error: current.raw_error.clone(),
    }
}

fn parse_agy_usage_json(raw: &str) -> Result<SubscriptionProviderData, (ConnectionStatus, String)> {
    // Some CLI invocations may print notices before the JSON object; extract from first '{'
    let json_slice = raw
        .find('{')
        .map(|i| &raw[i..])
        .unwrap_or(raw)
        .trim();

    let env: AgyUsageEnvelope = serde_json::from_str(json_slice).map_err(|e| {
        (
            ConnectionStatus::Error,
            format!("Resposta inesperada de agy usage --json: {e}"),
        )
    })?;

    if let Some(ref st) = env.status {
        if !st.eq_ignore_ascii_case("SUCCESS") {
            let msg = env
                .response
                .unwrap_or_else(|| format!("Status retornado pelo Antigravity CLI: {st}"));
            let status = if msg.to_ascii_lowercase().contains("sign in")
                || msg.to_ascii_lowercase().contains("auth")
                || msg.to_ascii_lowercase().contains("login")
            {
                ConnectionStatus::Expired
            } else {
                ConnectionStatus::Unavailable
            };
            return Err((status, msg));
        }
    }

    let groups = env
        .command
        .and_then(|c| c.data)
        .and_then(|d| d.groups)
        .unwrap_or_default();

    if groups.is_empty() {
        return Err((
            ConnectionStatus::Unavailable,
            "Antigravity CLI não retornou grupos de cota (verifique se está conectado a uma assinatura Google AI).".into(),
        ));
    }

    // Prefer the "Gemini Models" group for the primary 5h / weekly quota display
    let primary_group_idx = groups
        .iter()
        .position(|g| {
            g.name
                .as_deref()
                .map(|n| n.to_ascii_lowercase().contains("gemini"))
                .unwrap_or(false)
        })
        .unwrap_or(0);

    let mut primary_window: Option<QuotaWindow> = None;
    let mut weekly_window: Option<QuotaWindow> = None;
    let mut breakdown: Vec<BreakdownItem> = Vec::new();

    for (idx, group) in groups.iter().enumerate() {
        let group_name = group
            .name
            .clone()
            .unwrap_or_else(|| format!("Grupo {}", idx + 1));
        let buckets = group.buckets.as_deref().unwrap_or(&[]);

        for bucket in buckets {
            let Some(rem) = bucket.remaining_fraction else {
                continue;
            };
            let used = ((1.0 - rem) * 100.0).clamp(0.0, 100.0);
            let win_tag = bucket.window.as_deref().unwrap_or("").to_ascii_lowercase();
            let id_tag = bucket.id.as_deref().unwrap_or("").to_ascii_lowercase();
            let reset = bucket
                .reset_time
                .clone()
                .filter(|s| !s.trim().is_empty());

            let is_5h = win_tag == "5h" || id_tag.contains("5h");
            let is_weekly = win_tag == "weekly" || id_tag.contains("weekly");

            if idx == primary_group_idx {
                if is_5h && primary_window.is_none() {
                    primary_window = Some(QuotaWindow::available_window(
                        "Janela 5h",
                        "five_hour",
                        used,
                        reset.clone(),
                        None,
                    ));
                } else if is_weekly && weekly_window.is_none() {
                    weekly_window = Some(QuotaWindow::available_window(
                        "Limite semanal",
                        "weekly",
                        used,
                        reset.clone(),
                        None,
                    ));
                }
            }

            let short_win = if is_5h {
                "5h"
            } else if is_weekly {
                "Semanal"
            } else {
                bucket.name.as_deref().unwrap_or("Cota")
            };

            breakdown.push(BreakdownItem {
                label: format!("{group_name} · {short_win}"),
                used_percent: Some((used * 10.0).round() / 10.0),
                detail: reset,
            });
        }
    }

    if primary_window.is_none() {
        primary_window = Some(QuotaWindow::unavailable(
            "Janela 5h",
            "five_hour",
            "Não disponível",
        ));
    }
    if weekly_window.is_none() {
        weekly_window = Some(QuotaWindow::unavailable(
            "Limite semanal",
            "weekly",
            "Não disponível",
        ));
    }

    Ok(SubscriptionProviderData {
        id: "gemini".into(),
        name: "Gemini AI Pro".into(),
        plan_label: Some("Antigravity".into()),
        status: ConnectionStatus::Connected,
        status_message: None,
        source_description: "Antigravity CLI (agy usage --json)".into(),
        primary_window,
        weekly_window,
        extra_windows: Vec::new(),
        breakdown,
        last_updated: Some(Local::now().to_rfc3339()),
        stale: false,
        raw_error: None,
    })
}

async fn fetch_via_agy_cli(agy_bin: &PathBuf) -> Result<SubscriptionProviderData, (ConnectionStatus, String)> {
    let mut cmd = tokio::process::Command::new(agy_bin);
    cmd.args(["usage", "--json"])
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());

    #[cfg(windows)]
    {
        // DETACHED_PROCESS prevents Windows from spawning even a hidden `conhost.exe` /
        // Windows Terminal host for native `.exe` binaries like `agy.exe` on every refresh.
        // Batch wrappers (`.cmd`/`.bat`) keep CREATE_NO_WINDOW.
        const DETACHED_PROCESS: u32 = 0x00000008;
        const CREATE_NO_WINDOW: u32 = 0x08000000;
        let is_batch = agy_bin
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|ext| ext.eq_ignore_ascii_case("cmd") || ext.eq_ignore_ascii_case("bat"));
        cmd.creation_flags(if is_batch {
            CREATE_NO_WINDOW
        } else {
            DETACHED_PROCESS
        });
    }

    let output = tokio::time::timeout(Duration::from_secs(15), cmd.output())
        .await
        .map_err(|_| {
            (
                ConnectionStatus::Unavailable,
                "Tempo esgotado ao consultar agy usage --json.".into(),
            )
        })?
        .map_err(|e| {
            (
                ConnectionStatus::Error,
                format!("Falha ao executar agy CLI: {e}"),
            )
        })?;

    let stdout = String::from_utf8_lossy(&output.stdout).to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).to_string();

    if !output.status.success() && stdout.trim().is_empty() {
        let msg = if !stderr.trim().is_empty() {
            stderr.trim().to_string()
        } else {
            format!("agy usage --json retornou código {}", output.status)
        };
        let status = if msg.to_ascii_lowercase().contains("sign in")
            || msg.to_ascii_lowercase().contains("auth")
            || msg.to_ascii_lowercase().contains("login")
        {
            ConnectionStatus::Expired
        } else {
            ConnectionStatus::Unavailable
        };
        return Err((status, msg));
    }

    parse_agy_usage_json(&stdout)
}

async fn try_refresh_google_token(
    client: &Client,
    creds: &GeminiOAuthCreds,
) -> Option<String> {
    let refresh_token = creds.refresh_token.as_deref()?;
    let client_id = creds
        .client_id
        .clone()
        .or_else(|| std::env::var("GEMINI_OAUTH_CLIENT_ID").ok())?;
    let client_secret = creds
        .client_secret
        .clone()
        .or_else(|| std::env::var("GEMINI_OAUTH_CLIENT_SECRET").ok())?;

    let resp = client
        .post(GOOGLE_TOKEN_ENDPOINT)
        .form(&[
            ("grant_type", "refresh_token"),
            ("refresh_token", refresh_token),
            ("client_id", client_id.as_str()),
            ("client_secret", client_secret.as_str()),
        ])
        .send()
        .await
        .ok()?;
    if !resp.status().is_success() {
        return None;
    }
    let parsed: GoogleRefreshResponse = resp.json().await.ok()?;
    Some(parsed.access_token)
}

fn infer_window_label_from_reset(reset_iso: Option<&str>) -> (String, String) {
    if let Some(iso) = reset_iso {
        if let Ok(dt) = DateTime::parse_from_rfc3339(iso) {
            let secs = (dt.with_timezone(&Utc) - Utc::now()).num_seconds();
            if secs > 26 * 3600 {
                return ("Limite semanal".into(), "weekly".into());
            }
            if secs > 6 * 3600 {
                return ("Janela 24h".into(), "daily".into());
            }
            return ("Janela 5h".into(), "five_hour".into());
        }
    }
    ("Janela 5h".into(), "five_hour".into())
}

async fn fetch_via_gemini_cli_oauth(
    client: &Client,
    settings: &AppSettings,
) -> SubscriptionProviderData {
    let auth_path = resolve_auth_path(settings);
    let source_desc = "Sessão OAuth local (Gemini CLI)".to_string();

    let base_error = |status: ConnectionStatus, msg: &str, raw: Option<String>| {
        SubscriptionProviderData {
            id: "gemini".into(),
            name: "Gemini AI Pro".into(),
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
            "Conecte via Antigravity CLI (agy) ou npx @google/gemini-cli.",
            Some(format!("Arquivo ausente: {}", auth_path.display())),
        );
    }

    let content = match std::fs::read_to_string(&auth_path) {
        Ok(c) => c,
        Err(e) => {
            return base_error(
                ConnectionStatus::Error,
                "Não foi possível ler ~/.gemini/oauth_creds.json.",
                Some(e.to_string()),
            );
        }
    };

    let creds: GeminiOAuthCreds = match serde_json::from_str(&content) {
        Ok(c) => c,
        Err(e) => {
            return base_error(
                ConnectionStatus::Error,
                "Formato inválido em oauth_creds.json.",
                Some(e.to_string()),
            );
        }
    };

    let mut access_token = match creds.access_token.clone().filter(|t| !t.trim().is_empty()) {
        Some(t) => t,
        None => {
            return base_error(
                ConnectionStatus::Unconfigured,
                "Token de acesso Gemini ausente em oauth_creds.json.",
                None,
            );
        }
    };

    if let Some(exp_ms) = creds.expiry_date {
        if Utc::now().timestamp_millis() >= exp_ms {
            if let Some(new_tok) = try_refresh_google_token(client, &creds).await {
                access_token = new_tok;
            }
        }
    }

    let mut project_id: Option<String> = None;
    let mut plan_label: Option<String> = None;

    if let Ok(resp) = client
        .post(LOAD_CODE_ASSIST_ENDPOINT)
        .header("Authorization", format!("Bearer {access_token}"))
        .json(&serde_json::json!({
            "metadata": {
                "ideType": "IDE_UNSPECIFIED",
                "platform": "PLATFORM_UNSPECIFIED",
                "pluginType": "GEMINI"
            }
        }))
        .send()
        .await
    {
        if resp.status().is_success() {
            if let Ok(info) = resp.json::<LoadCodeAssistResponse>().await {
                project_id = info.cloudaicompanion_project;
                if let Some(tier) = info.current_tier {
                    plan_label = tier.name.or(tier.id);
                }
            }
        }
    }

    let payload = match project_id {
        Some(ref pid) if !pid.is_empty() => serde_json::json!({ "project": pid }),
        _ => serde_json::json!({}),
    };

    let resp = match client
        .post(RETRIEVE_QUOTA_ENDPOINT)
        .header("Authorization", format!("Bearer {access_token}"))
        .json(&payload)
        .send()
        .await
    {
        Ok(r) => r,
        Err(e) => {
            return base_error(
                ConnectionStatus::Unavailable,
                "Serviço Gemini temporariamente inacessível.",
                Some(e.to_string()),
            );
        }
    };

    let status_code = resp.status();
    if status_code.as_u16() == 401 || status_code.as_u16() == 403 {
        return base_error(
            ConnectionStatus::Expired,
            "Sessão expirada. Reautentique via npx @google/gemini-cli.",
            Some(format!("HTTP {}", status_code.as_u16())),
        );
    }

    if !status_code.is_success() {
        return base_error(
            ConnectionStatus::Unavailable,
            "Endpoint de cota do Gemini indisponível.",
            Some(format!("HTTP {}", status_code.as_u16())),
        );
    }

    let body: RetrieveUserQuotaResponse = match resp.json().await {
        Ok(b) => b,
        Err(e) => {
            return base_error(
                ConnectionStatus::Error,
                "Resposta de cota do Gemini em formato inesperado.",
                Some(e.to_string()),
            );
        }
    };

    let buckets = body.buckets.unwrap_or_default();
    if buckets.is_empty() {
        return SubscriptionProviderData {
            id: "gemini".into(),
            name: "Gemini AI Pro".into(),
            plan_label,
            status: ConnectionStatus::Connected,
            status_message: Some("Nenhum limite ativo retornado pela conta.".into()),
            source_description: source_desc,
            primary_window: Some(QuotaWindow::unavailable(
                "Janela 5h",
                "five_hour",
                "Não disponível",
            )),
            weekly_window: Some(QuotaWindow::unavailable(
                "Limite semanal",
                "weekly",
                "Não disponível",
            )),
            extra_windows: Vec::new(),
            breakdown: Vec::new(),
            last_updated: Some(Local::now().to_rfc3339()),
            stale: false,
            raw_error: None,
        };
    }

    let mut primary_candidate: Option<(f64, String, String, Option<String>)> = None;
    let mut weekly_candidate: Option<(f64, Option<String>)> = None;
    let mut breakdown = Vec::new();

    for b in &buckets {
        let Some(rem) = b.remaining_fraction else {
            continue;
        };
        let used = ((1.0 - rem) * 100.0).clamp(0.0, 100.0);
        let model = b
            .model_id
            .clone()
            .unwrap_or_else(|| "Modelo padrão".into());
        let (label, kind) = infer_window_label_from_reset(b.reset_time.as_deref());

        breakdown.push(BreakdownItem {
            label: model.clone(),
            used_percent: Some((used * 10.0).round() / 10.0),
            detail: b.reset_time.clone(),
        });

        let is_pro = model.to_ascii_lowercase().contains("pro");
        if kind == "weekly" {
            if weekly_candidate.as_ref().is_none_or(|c| used > c.0) {
                weekly_candidate = Some((used, b.reset_time.clone()));
            }
        } else {
            let replace = match &primary_candidate {
                None => true,
                Some((prev_used, _, _, _)) => is_pro && used >= *prev_used || used > *prev_used,
            };
            if replace {
                primary_candidate = Some((used, label, kind, b.reset_time.clone()));
            }
        }
    }

    let primary_window = match primary_candidate {
        Some((used, label, kind, reset)) => {
            Some(QuotaWindow::available_window(label, kind, used, reset, None))
        }
        None => Some(QuotaWindow::unavailable(
            "Janela 5h",
            "five_hour",
            "Não disponível",
        )),
    };

    let weekly_window = match weekly_candidate {
        Some((used, reset)) => Some(QuotaWindow::available_window(
            "Limite semanal",
            "weekly",
            used,
            reset,
            None,
        )),
        None => Some(QuotaWindow::unavailable(
            "Limite semanal",
            "weekly",
            "Não exposto pela API de cota",
        )),
    };

    SubscriptionProviderData {
        id: "gemini".into(),
        name: "Gemini AI Pro".into(),
        plan_label: plan_label.or_else(|| Some("AI Pro".into())),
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

pub async fn fetch(client: &Client, settings: &AppSettings) -> SubscriptionProviderData {
    // 1. Prefer official Antigravity CLI (`agy usage --json`) when available
    if let Some(agy_bin) = resolve_agy_binary(settings) {
        match fetch_via_agy_cli(&agy_bin).await {
            Ok(data) => return data,
            Err((status, err_msg)) => {
                // If Gemini CLI OAuth exists as a fallback, try it before returning error
                let oauth_path = resolve_auth_path(settings);
                if oauth_path.exists() {
                    let fallback = fetch_via_gemini_cli_oauth(client, settings).await;
                    if fallback.status == ConnectionStatus::Connected {
                        return fallback;
                    }
                }
                return SubscriptionProviderData {
                    id: "gemini".into(),
                    name: "Gemini AI Pro".into(),
                    plan_label: Some("Antigravity".into()),
                    status,
                    status_message: Some(err_msg.clone()),
                    source_description: "Antigravity CLI (agy usage --json)".into(),
                    primary_window: None,
                    weekly_window: None,
                    extra_windows: Vec::new(),
                    breakdown: Vec::new(),
                    last_updated: None,
                    stale: false,
                    raw_error: Some(err_msg),
                };
            }
        }
    }

    // 2. Fallback to Gemini CLI OAuth session (`~/.gemini/oauth_creds.json`)
    fetch_via_gemini_cli_oauth(client, settings).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_official_agy_usage_json() {
        let sample = r#"{
            "status": "SUCCESS",
            "command": {
                "name": "usage",
                "data": {
                    "groups": [
                        {
                            "name": "Gemini Models",
                            "buckets": [
                                {
                                    "id": "gemini-weekly",
                                    "name": "Weekly Limit Remaining",
                                    "window": "weekly",
                                    "remaining_fraction": 0.8016,
                                    "reset_time": "2026-12-20T20:53:37Z"
                                },
                                {
                                    "id": "gemini-5h",
                                    "name": "Five Hour Limit Remaining",
                                    "window": "5h",
                                    "remaining_fraction": 0.8517,
                                    "reset_time": "2026-12-16T19:00:34Z"
                                }
                            ]
                        },
                        {
                            "name": "Claude and GPT models",
                            "buckets": [
                                {
                                    "id": "3p-weekly",
                                    "name": "Weekly Limit Remaining",
                                    "window": "weekly",
                                    "remaining_fraction": 1.0
                                }
                            ]
                        }
                    ]
                }
            }
        }"#;

        let parsed = parse_agy_usage_json(sample).expect("parse failed");
        assert_eq!(parsed.status, ConnectionStatus::Connected);
        assert_eq!(parsed.plan_label.as_deref(), Some("Antigravity"));

        let w5 = parsed.primary_window.expect("5h missing");
        assert_eq!(w5.used_percent, Some(14.8));
        assert_eq!(w5.remaining_percent, Some(85.2));
        assert_eq!(w5.resets_at.as_deref(), Some("2026-12-16T19:00:34Z"));

        let ww = parsed.weekly_window.expect("weekly missing");
        assert_eq!(ww.used_percent, Some(19.8));
        assert_eq!(ww.remaining_percent, Some(80.2));
        assert_eq!(ww.resets_at.as_deref(), Some("2026-12-20T20:53:37Z"));

        assert_eq!(parsed.breakdown.len(), 3);
    }
}
