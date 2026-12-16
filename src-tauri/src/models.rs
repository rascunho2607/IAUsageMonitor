use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ConnectionStatus {
    Connected,
    LocalOnly,
    Expired,
    Unconfigured,
    Unavailable,
    Error,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QuotaWindow {
    pub label: String,
    pub window_kind: String, // "five_hour" | "weekly" | "daily" | "custom"
    pub used_percent: Option<f64>,
    pub remaining_percent: Option<f64>,
    pub resets_at: Option<String>,
    pub reset_after_seconds: Option<i64>,
    pub available: bool,
    pub unavailable_reason: Option<String>,
}

impl QuotaWindow {
    pub fn available_window(
        label: impl Into<String>,
        window_kind: impl Into<String>,
        used_percent: f64,
        resets_at: Option<String>,
        reset_after_seconds: Option<i64>,
    ) -> Self {
        let clamped_used = used_percent.clamp(0.0, 100.0);
        let remaining = (100.0 - clamped_used).clamp(0.0, 100.0);
        Self {
            label: label.into(),
            window_kind: window_kind.into(),
            used_percent: Some((clamped_used * 10.0).round() / 10.0),
            remaining_percent: Some((remaining * 10.0).round() / 10.0),
            resets_at,
            reset_after_seconds,
            available: true,
            unavailable_reason: None,
        }
    }

    pub fn unavailable(
        label: impl Into<String>,
        window_kind: impl Into<String>,
        reason: impl Into<String>,
    ) -> Self {
        Self {
            label: label.into(),
            window_kind: window_kind.into(),
            used_percent: None,
            remaining_percent: None,
            resets_at: None,
            reset_after_seconds: None,
            available: false,
            unavailable_reason: Some(reason.into()),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BreakdownItem {
    pub label: String,
    pub used_percent: Option<f64>,
    pub detail: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SubscriptionProviderData {
    pub id: String,
    pub name: String,
    pub plan_label: Option<String>,
    pub status: ConnectionStatus,
    pub status_message: Option<String>,
    pub source_description: String,
    pub primary_window: Option<QuotaWindow>,
    pub weekly_window: Option<QuotaWindow>,
    pub extra_windows: Vec<QuotaWindow>,
    pub breakdown: Vec<BreakdownItem>,
    pub last_updated: Option<String>,
    pub stale: bool,
    pub raw_error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct TokenBreakdown {
    pub input_tokens: i64,
    pub output_tokens: i64,
    pub cache_read_tokens: i64,
    pub cache_write_tokens: i64,
    pub total_tokens: i64,
    pub request_count: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelTokenBreakdown {
    pub model: String,
    pub input_tokens: i64,
    pub output_tokens: i64,
    pub cache_tokens: i64,
    pub total_tokens: i64,
    pub request_count: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeepSeekPeriodSummary {
    pub period_start: String,
    pub period_end: String,
    pub totals: TokenBreakdown,
    pub by_model: Vec<ModelTokenBreakdown>,
    pub cost_total: Option<f64>,
    pub cost_currency: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeepSeekBalance {
    pub is_available: bool,
    pub currency: String,
    pub total_balance: String,
    pub granted_balance: Option<String>,
    pub topped_up_balance: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeepSeekData {
    pub status: ConnectionStatus,
    pub status_message: Option<String>,
    pub current_week: DeepSeekPeriodSummary,
    pub last_30_days: DeepSeekPeriodSummary,
    pub balance: Option<DeepSeekBalance>,
    pub has_api_key: bool,
    pub proxy_enabled: bool,
    pub proxy_running: bool,
    pub proxy_url: String,
    pub include_opencode: bool,
    pub capture_note: String,
    pub last_updated: Option<String>,
    pub raw_error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DashboardState {
    pub chatgpt: SubscriptionProviderData,
    pub gemini: SubscriptionProviderData,
    pub claude: SubscriptionProviderData,
    pub deepseek: DeepSeekData,
    pub last_global_refresh: Option<String>,
    pub is_refreshing: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct EnabledProviders {
    pub chatgpt: bool,
    pub claude: bool,
    pub gemini: bool,
    pub deepseek: bool,
}

impl Default for EnabledProviders {
    fn default() -> Self {
        Self {
            chatgpt: true,
            claude: true,
            gemini: false,
            deepseek: false,
        }
    }
}

fn default_language() -> String {
    "pt".to_string()
}

fn default_true() -> bool {
    true
}

fn default_mascot_mode() -> String {
    "disabled".to_string()
}

fn default_mascot_speed() -> String {
    "normal".to_string()
}

fn default_mascot_size() -> String {
    "medium".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct MascotSettings {
    #[serde(default = "default_mascot_mode")]
    pub mode: String, // "disabled" | "window" | "desktop"
    #[serde(default = "default_mascot_speed")]
    pub speed: String, // "slow" | "normal" | "fast"
    #[serde(default = "default_mascot_size")]
    pub size: String, // "small" | "medium" | "large"
    #[serde(default)]
    pub movement_paused: bool,
    #[serde(default = "default_true")]
    pub react_to_cursor: bool,
    #[serde(default = "default_true")]
    pub react_to_app_events: bool,
    #[serde(default = "default_true")]
    pub random_behaviors: bool,
    #[serde(default)]
    pub desktop_x: Option<i32>,
    #[serde(default)]
    pub desktop_y: Option<i32>,
}

impl Default for MascotSettings {
    fn default() -> Self {
        Self {
            mode: default_mascot_mode(),
            speed: default_mascot_speed(),
            size: default_mascot_size(),
            movement_paused: false,
            react_to_cursor: true,
            react_to_app_events: true,
            random_behaviors: true,
            desktop_x: None,
            desktop_y: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MonitorWorkArea {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
    pub is_primary: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CursorPoint {
    pub x: i32,
    pub y: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    pub theme: String, // "light" | "dark" | "auto"
    #[serde(default = "default_language")]
    pub language: String, // "pt" | "en" | "es"
    #[serde(default)]
    pub language_selected: bool,
    #[serde(default)]
    pub compact_mode: bool,
    #[serde(default)]
    pub show_remaining_quota: bool,
    #[serde(default)]
    pub enabled_providers: EnabledProviders,
    #[serde(default)]
    pub mascot: MascotSettings,
    pub auto_refresh: bool,
    pub refresh_interval_seconds: u64,
    pub start_with_windows: bool,
    pub start_minimized_to_tray: bool,
    #[serde(default)]
    pub always_on_top: bool,
    pub deepseek_proxy_enabled: bool,
    pub deepseek_proxy_port: u16,
    pub deepseek_include_opencode: bool,
    pub chatgpt_auth_path: String,
    pub claude_auth_path: String,
    pub gemini_auth_path: String,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            theme: "auto".to_string(),
            language: default_language(),
            language_selected: false,
            compact_mode: false,
            show_remaining_quota: false,
            enabled_providers: EnabledProviders::default(),
            mascot: MascotSettings::default(),
            auto_refresh: true,
            refresh_interval_seconds: 300,
            start_with_windows: false,
            start_minimized_to_tray: false,
            always_on_top: false,
            deepseek_proxy_enabled: true,
            deepseek_proxy_port: 43118,
            deepseek_include_opencode: false,
            chatgpt_auth_path: String::new(),
            claude_auth_path: String::new(),
            gemini_auth_path: String::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeepSeekUsageEvent {
    pub event_key: String,
    pub source: String, // "proxy" | "csv" | "opencode"
    pub occurred_at: i64,
    pub model: String,
    pub input_tokens: i64,
    pub output_tokens: i64,
    pub cache_read_tokens: i64,
    pub cache_write_tokens: i64,
    pub total_tokens: i64,
    pub request_count: i64,
    pub request_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeepSeekCostEvent {
    pub event_key: String,
    pub source: String,
    pub occurred_at: i64,
    pub model: String,
    pub wallet_type: String,
    pub cost: f64,
    pub currency: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IntegrationDiagnostic {
    pub id: String,
    pub name: String,
    pub status: ConnectionStatus,
    pub auth_source: String,
    pub auth_detected: bool,
    pub endpoint: String,
    pub notes: String,
    pub last_sync: Option<String>,
    pub last_error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CsvImportResult {
    pub kind: String, // "amount" | "cost" | "generic"
    pub imported: usize,
    pub updated: usize,
    pub skipped_duplicates: usize,
    pub invalid_rows: usize,
}
