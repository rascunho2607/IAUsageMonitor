//! Local SQLite persistence for settings, DPAPI-encrypted secrets, provider snapshots,
//! and deduplicated DeepSeek token usage history with local-timezone calendar calculations.

use crate::models::{
    AppSettings, DeepSeekCostEvent, DeepSeekPeriodSummary, DeepSeekUsageEvent, ModelTokenBreakdown,
    SubscriptionProviderData, TokenBreakdown,
};
use crate::secrets;
use chrono::{DateTime, Datelike, Duration, Local, NaiveDate, NaiveTime, TimeZone};
use rusqlite::{params, Connection, OptionalExtension};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

pub struct Database {
    conn: Mutex<Connection>,
}

impl Database {
    pub fn open_default() -> Result<Self, String> {
        let dir = app_data_dir()?;
        std::fs::create_dir_all(&dir)
            .map_err(|e| format!("Falha ao criar diretório de dados: {e}"))?;
        let db_path = dir.join("usage.db");
        Self::open_path(&db_path)
    }

    pub fn open_path(path: &Path) -> Result<Self, String> {
        let conn = Connection::open(path)
            .map_err(|e| format!("Falha ao abrir banco SQLite local: {e}"))?;
        conn.pragma_update(None, "journal_mode", "WAL").ok();
        conn.pragma_update(None, "synchronous", "NORMAL").ok();
        let db = Self {
            conn: Mutex::new(conn),
        };
        db.init_schema()?;
        Ok(db)
    }

    #[cfg(test)]
    pub fn open_in_memory() -> Result<Self, String> {
        let conn = Connection::open_in_memory().map_err(|e| e.to_string())?;
        let db = Self {
            conn: Mutex::new(conn),
        };
        db.init_schema()?;
        Ok(db)
    }

    fn init_schema(&self) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        conn.execute_batch(
            r#"
            CREATE TABLE IF NOT EXISTS settings (
                key TEXT PRIMARY KEY,
                value TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS secrets (
                key TEXT PRIMARY KEY,
                encrypted_blob BLOB NOT NULL
            );

            CREATE TABLE IF NOT EXISTS provider_snapshots (
                provider TEXT PRIMARY KEY,
                fetched_at TEXT NOT NULL,
                status TEXT NOT NULL,
                payload_json TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS provider_history (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                provider TEXT NOT NULL,
                fetched_at TEXT NOT NULL,
                status TEXT NOT NULL,
                primary_used REAL,
                weekly_used REAL
            );

            CREATE INDEX IF NOT EXISTS idx_provider_history_provider_time
                ON provider_history (provider, fetched_at DESC);

            CREATE TABLE IF NOT EXISTS deepseek_usage_events (
                event_key TEXT PRIMARY KEY,
                source TEXT NOT NULL,
                occurred_at INTEGER NOT NULL,
                model TEXT NOT NULL,
                input_tokens INTEGER NOT NULL,
                output_tokens INTEGER NOT NULL,
                cache_read_tokens INTEGER NOT NULL,
                cache_write_tokens INTEGER NOT NULL,
                total_tokens INTEGER NOT NULL,
                request_count INTEGER NOT NULL DEFAULT 1,
                request_id TEXT
            );

            CREATE INDEX IF NOT EXISTS idx_deepseek_occurred_at
                ON deepseek_usage_events (occurred_at);

            CREATE INDEX IF NOT EXISTS idx_deepseek_source_occurred
                ON deepseek_usage_events (source, occurred_at);

            CREATE TABLE IF NOT EXISTS deepseek_cost_events (
                event_key TEXT PRIMARY KEY,
                source TEXT NOT NULL,
                occurred_at INTEGER NOT NULL,
                model TEXT NOT NULL,
                wallet_type TEXT NOT NULL,
                cost REAL NOT NULL,
                currency TEXT NOT NULL
            );

            CREATE INDEX IF NOT EXISTS idx_deepseek_cost_occurred_at
                ON deepseek_cost_events (occurred_at);
            "#,
        )
        .map_err(|e| format!("Falha ao inicializar schema SQLite: {e}"))?;

        // Safe migration for existing databases created before `request_count` column existed
        let has_req_count: bool = conn
            .prepare("PRAGMA table_info(deepseek_usage_events)")
            .and_then(|mut stmt| {
                let cols = stmt
                    .query_map([], |row| row.get::<_, String>(1))?
                    .filter_map(|r| r.ok())
                    .collect::<Vec<_>>();
                Ok(cols.iter().any(|c| c == "request_count"))
            })
            .unwrap_or(false);
        if !has_req_count {
            conn.execute(
                "ALTER TABLE deepseek_usage_events ADD COLUMN request_count INTEGER NOT NULL DEFAULT 1",
                [],
            )
            .ok();
        }
        Ok(())
    }

    // --- Settings ---

    pub fn load_settings(&self) -> Result<AppSettings, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let raw: Option<String> = conn
            .query_row(
                "SELECT value FROM settings WHERE key = 'app_settings'",
                [],
                |row| row.get(0),
            )
            .optional()
            .map_err(|e| e.to_string())?;

        match raw {
            Some(json_str) => serde_json::from_str(&json_str)
                .map_err(|e| format!("Configurações corrompidas: {e}")),
            None => Ok(AppSettings::default()),
        }
    }

    pub fn save_settings(&self, settings: &AppSettings) -> Result<(), String> {
        let json_str = serde_json::to_string(settings).map_err(|e| e.to_string())?;
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        conn.execute(
            "INSERT INTO settings (key, value) VALUES ('app_settings', ?1)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            params![json_str],
        )
        .map_err(|e| e.to_string())?;
        Ok(())
    }

    // --- DPAPI Encrypted Secrets ---

    pub fn set_secret(&self, key: &str, plaintext: &str) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        if plaintext.trim().is_empty() {
            conn.execute("DELETE FROM secrets WHERE key = ?1", params![key])
                .map_err(|e| e.to_string())?;
            return Ok(());
        }
        let encrypted = secrets::protect_bytes(plaintext.trim().as_bytes())?;
        conn.execute(
            "INSERT INTO secrets (key, encrypted_blob) VALUES (?1, ?2)
             ON CONFLICT(key) DO UPDATE SET encrypted_blob = excluded.encrypted_blob",
            params![key, encrypted],
        )
        .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn get_secret(&self, key: &str) -> Result<Option<String>, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let blob: Option<Vec<u8>> = conn
            .query_row(
                "SELECT encrypted_blob FROM secrets WHERE key = ?1",
                params![key],
                |row| row.get(0),
            )
            .optional()
            .map_err(|e| e.to_string())?;

        match blob {
            Some(bytes) if !bytes.is_empty() => {
                let decrypted = secrets::unprotect_bytes(&bytes)?;
                let value = String::from_utf8(decrypted)
                    .map_err(|_| "Credencial armazenada inválida.".to_string())?;
                Ok(Some(value))
            }
            _ => Ok(None),
        }
    }

    pub fn has_secret(&self, key: &str) -> bool {
        self.get_secret(key)
            .ok()
            .flatten()
            .map(|v| !v.is_empty())
            .unwrap_or(false)
    }

    // --- Provider Snapshots ---

    pub fn save_provider_snapshot(
        &self,
        data: &SubscriptionProviderData,
    ) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let payload = serde_json::to_string(data).map_err(|e| e.to_string())?;
        let fetched_at = data
            .last_updated
            .clone()
            .unwrap_or_else(|| Local::now().to_rfc3339());
        let status = serde_json::to_string(&data.status).unwrap_or_else(|_| "\"unknown\"".into());

        conn.execute(
            "INSERT INTO provider_snapshots (provider, fetched_at, status, payload_json)
             VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT(provider) DO UPDATE SET
               fetched_at = excluded.fetched_at,
               status = excluded.status,
               payload_json = excluded.payload_json",
            params![data.id, fetched_at, status, payload],
        )
        .map_err(|e| e.to_string())?;

        let primary_used = data.primary_window.as_ref().and_then(|w| w.used_percent);
        let weekly_used = data.weekly_window.as_ref().and_then(|w| w.used_percent);
        conn.execute(
            "INSERT INTO provider_history (provider, fetched_at, status, primary_used, weekly_used)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![data.id, fetched_at, status, primary_used, weekly_used],
        )
        .ok();

        Ok(())
    }

    pub fn load_provider_snapshot(
        &self,
        provider_id: &str,
    ) -> Result<Option<SubscriptionProviderData>, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let raw: Option<String> = conn
            .query_row(
                "SELECT payload_json FROM provider_snapshots WHERE provider = ?1",
                params![provider_id],
                |row| row.get(0),
            )
            .optional()
            .map_err(|e| e.to_string())?;

        match raw {
            Some(json) => Ok(serde_json::from_str(&json).ok()),
            None => Ok(None),
        }
    }

    // --- DeepSeek Usage Events (Deduplicated) ---

    /// Inserts or updates a DeepSeek usage event, deduplicating by `event_key`.
    /// When a streaming call, retry, or newer partial-day CSV export updates the same key,
    /// `MAX(...)` ensures we keep the final non-zero totals without double-counting.
    /// Returns `(inserted, updated)`.
    pub fn upsert_deepseek_event(&self, event: &DeepSeekUsageEvent) -> Result<(bool, bool), String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let prev: Option<(i64, i64, i64, i64, i64, i64)> = conn
            .query_row(
                "SELECT input_tokens, output_tokens, cache_read_tokens, cache_write_tokens, total_tokens, request_count
                 FROM deepseek_usage_events WHERE event_key = ?1",
                params![event.event_key],
                |row| {
                    Ok((
                        row.get(0)?,
                        row.get(1)?,
                        row.get(2)?,
                        row.get(3)?,
                        row.get(4)?,
                        row.get(5)?,
                    ))
                },
            )
            .optional()
            .map_err(|e| e.to_string())?;

        let input = event.input_tokens.max(0);
        let output = event.output_tokens.max(0);
        let cache_r = event.cache_read_tokens.max(0);
        let cache_w = event.cache_write_tokens.max(0);
        let computed_total = if event.total_tokens > 0 {
            event.total_tokens
        } else {
            input + output + cache_r + cache_w
        }
        .max(0);
        let req_count = event.request_count.max(0);

        conn.execute(
            "INSERT INTO deepseek_usage_events (
                event_key, source, occurred_at, model,
                input_tokens, output_tokens, cache_read_tokens, cache_write_tokens,
                total_tokens, request_count, request_id
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)
            ON CONFLICT(event_key) DO UPDATE SET
                input_tokens = MAX(deepseek_usage_events.input_tokens, excluded.input_tokens),
                output_tokens = MAX(deepseek_usage_events.output_tokens, excluded.output_tokens),
                cache_read_tokens = MAX(deepseek_usage_events.cache_read_tokens, excluded.cache_read_tokens),
                cache_write_tokens = MAX(deepseek_usage_events.cache_write_tokens, excluded.cache_write_tokens),
                total_tokens = MAX(deepseek_usage_events.total_tokens, excluded.total_tokens),
                request_count = MAX(deepseek_usage_events.request_count, excluded.request_count)",
            params![
                event.event_key,
                event.source,
                event.occurred_at,
                event.model,
                input,
                output,
                cache_r,
                cache_w,
                computed_total,
                req_count,
                event.request_id,
            ],
        )
        .map_err(|e| e.to_string())?;

        match prev {
            None => Ok((true, false)),
            Some((pi, po, pcr, pcw, pt, pr)) => {
                let changed = input > pi
                    || output > po
                    || cache_r > pcr
                    || cache_w > pcw
                    || computed_total > pt
                    || req_count > pr;
                Ok((false, changed))
            }
        }
    }

    /// Inserts or updates a DeepSeek daily cost record from `cost-*.csv`.
    /// Returns `(inserted, updated)`.
    pub fn upsert_deepseek_cost(&self, event: &DeepSeekCostEvent) -> Result<(bool, bool), String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let prev_cost: Option<f64> = conn
            .query_row(
                "SELECT cost FROM deepseek_cost_events WHERE event_key = ?1",
                params![event.event_key],
                |row| row.get(0),
            )
            .optional()
            .map_err(|e| e.to_string())?;

        let cost = event.cost.max(0.0);

        conn.execute(
            "INSERT INTO deepseek_cost_events (
                event_key, source, occurred_at, model, wallet_type, cost, currency
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
            ON CONFLICT(event_key) DO UPDATE SET
                cost = MAX(deepseek_cost_events.cost, excluded.cost)",
            params![
                event.event_key,
                event.source,
                event.occurred_at,
                event.model,
                event.wallet_type,
                cost,
                event.currency,
            ],
        )
        .map_err(|e| e.to_string())?;

        match prev_cost {
            None => Ok((true, false)),
            Some(old) => Ok((false, cost > old + 1e-12)),
        }
    }

    pub fn query_deepseek_period(
        &self,
        start_ts: i64,
        end_ts: i64,
        start_iso: String,
        end_iso: String,
        include_opencode: bool,
    ) -> Result<DeepSeekPeriodSummary, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let source_filter = if include_opencode {
            "source IN ('proxy', 'csv', 'claude_delegate', 'opencode')"
        } else {
            "source IN ('proxy', 'csv', 'claude_delegate')"
        };

        struct UsageRow {
            source: String,
            occurred_at: i64,
            model: String,
            input_tokens: i64,
            output_tokens: i64,
            cache_read_tokens: i64,
            cache_write_tokens: i64,
            total_tokens: i64,
            request_count: i64,
        }

        let usage_sql = format!(
            "SELECT
                source,
                occurred_at,
                model,
                input_tokens,
                output_tokens,
                cache_read_tokens,
                cache_write_tokens,
                total_tokens,
                request_count
             FROM deepseek_usage_events
             WHERE occurred_at >= ?1 AND occurred_at <= ?2 AND {source_filter}"
        );

        let mut stmt = conn.prepare(&usage_sql).map_err(|e| e.to_string())?;
        let raw_rows: Vec<UsageRow> = stmt
            .query_map(params![start_ts, end_ts], |row| {
                Ok(UsageRow {
                    source: row.get(0)?,
                    occurred_at: row.get(1)?,
                    model: row.get(2)?,
                    input_tokens: row.get(3)?,
                    output_tokens: row.get(4)?,
                    cache_read_tokens: row.get(5)?,
                    cache_write_tokens: row.get(6)?,
                    total_tokens: row.get(7)?,
                    request_count: row.get(8)?,
                })
            })
            .map_err(|e| e.to_string())?
            .filter_map(|r| r.ok())
            .collect();

        // Reconcile official CSV daily buckets vs live local sources per local calendar day
        // so historical days that already have a CSV import are never double-counted, while
        // newer days (or partial-day CSVs later exceeded by live calls) update automatically.
        let mut by_day: HashMap<NaiveDate, (Vec<UsageRow>, Vec<UsageRow>)> = HashMap::new();
        for row in raw_rows {
            let day = local_day_from_ts(row.occurred_at);
            let entry = by_day.entry(day).or_default();
            if row.source == "csv" {
                entry.0.push(row);
            } else {
                entry.1.push(row);
            }
        }

        let mut totals = TokenBreakdown::default();
        let mut model_map: HashMap<String, ModelTokenBreakdown> = HashMap::new();

        for (_day, (csv_rows, live_rows)) in by_day {
            let csv_total: i64 = csv_rows.iter().map(|r| r.total_tokens).sum();
            let live_total: i64 = live_rows.iter().map(|r| r.total_tokens).sum();
            let chosen = if !csv_rows.is_empty() && (live_rows.is_empty() || csv_total >= live_total)
            {
                csv_rows
            } else {
                live_rows
            };

            for r in chosen {
                totals.input_tokens += r.input_tokens;
                totals.output_tokens += r.output_tokens;
                totals.cache_read_tokens += r.cache_read_tokens;
                totals.cache_write_tokens += r.cache_write_tokens;
                totals.total_tokens += r.total_tokens;
                totals.request_count += r.request_count;

                let m = model_map.entry(r.model.clone()).or_insert_with(|| {
                    ModelTokenBreakdown {
                        model: r.model,
                        input_tokens: 0,
                        output_tokens: 0,
                        cache_tokens: 0,
                        total_tokens: 0,
                        request_count: 0,
                    }
                });
                m.input_tokens += r.input_tokens;
                m.output_tokens += r.output_tokens;
                m.cache_tokens += r.cache_read_tokens + r.cache_write_tokens;
                m.total_tokens += r.total_tokens;
                m.request_count += r.request_count;
            }
        }

        let mut by_model: Vec<ModelTokenBreakdown> = model_map.into_values().collect();
        by_model.sort_by(|a, b| {
            b.total_tokens
                .cmp(&a.total_tokens)
                .then_with(|| a.model.cmp(&b.model))
        });

        let cost_sql = format!(
            "SELECT source, occurred_at, cost, currency
             FROM deepseek_cost_events
             WHERE occurred_at >= ?1 AND occurred_at <= ?2 AND {source_filter}"
        );
        let mut cost_stmt = conn.prepare(&cost_sql).map_err(|e| e.to_string())?;
        let mut cost_by_currency_day: HashMap<(String, NaiveDate), (f64, f64)> = HashMap::new();
        let cost_iter = cost_stmt
            .query_map(params![start_ts, end_ts], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, i64>(1)?,
                    row.get::<_, f64>(2)?,
                    row.get::<_, String>(3)?,
                ))
            })
            .map_err(|e| e.to_string())?;

        for row in cost_iter.flatten() {
            let (source, occurred_at, cost, currency) = row;
            let day = local_day_from_ts(occurred_at);
            let entry = cost_by_currency_day.entry((currency, day)).or_insert((0.0, 0.0));
            if source == "csv" {
                entry.0 += cost;
            } else {
                entry.1 += cost;
            }
        }

        let mut cost_by_currency: HashMap<String, f64> = HashMap::new();
        for ((currency, _day), (csv_cost, live_cost)) in cost_by_currency_day {
            *cost_by_currency.entry(currency).or_insert(0.0) += csv_cost.max(live_cost);
        }

        let mut currency_totals: Vec<(String, f64)> = cost_by_currency
            .into_iter()
            .filter(|(_, total)| *total > 0.0)
            .collect();
        currency_totals.sort_by(|a, b| {
            let a_usd = if a.0 == "USD" { 0 } else { 1 };
            let b_usd = if b.0 == "USD" { 0 } else { 1 };
            a_usd
                .cmp(&b_usd)
                .then_with(|| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal))
        });

        let (cost_total, cost_currency) = match currency_totals.into_iter().next() {
            Some((cur, total)) => (Some(total), Some(cur)),
            None => (None, None),
        };

        Ok(DeepSeekPeriodSummary {
            period_start: start_iso,
            period_end: end_iso,
            totals,
            by_model,
            cost_total,
            cost_currency,
        })
    }

    pub fn query_deepseek_summaries(
        &self,
        now: DateTime<Local>,
        include_opencode: bool,
    ) -> Result<(DeepSeekPeriodSummary, DeepSeekPeriodSummary), String> {
        let (week_start, week_end) = current_calendar_week_bounds(now);
        let (rolling_start, rolling_end) = rolling_30_days_bounds(now);

        let week = self.query_deepseek_period(
            week_start.timestamp(),
            week_end.timestamp(),
            week_start.to_rfc3339(),
            week_end.to_rfc3339(),
            include_opencode,
        )?;
        let rolling = self.query_deepseek_period(
            rolling_start.timestamp(),
            rolling_end.timestamp(),
            rolling_start.to_rfc3339(),
            rolling_end.to_rfc3339(),
            include_opencode,
        )?;
        Ok((week, rolling))
    }

    pub fn count_deepseek_events(&self, include_opencode: bool) -> i64 {
        let Ok(conn) = self.conn.lock() else {
            return 0;
        };
        let sql = if include_opencode {
            "SELECT COUNT(*) FROM deepseek_usage_events WHERE source IN ('proxy', 'csv', 'claude_delegate', 'opencode')"
        } else {
            "SELECT COUNT(*) FROM deepseek_usage_events WHERE source IN ('proxy', 'csv', 'claude_delegate')"
        };
        let usage_count: i64 = conn.query_row(sql, [], |r| r.get(0)).unwrap_or(0);
        let cost_count: i64 = conn
            .query_row("SELECT COUNT(*) FROM deepseek_cost_events", [], |r| r.get(0))
            .unwrap_or(0);
        usage_count + cost_count
    }
}

fn local_day_from_ts(ts: i64) -> NaiveDate {
    Local
        .timestamp_opt(ts, 0)
        .single()
        .map(|dt| dt.date_naive())
        .or_else(|| {
            DateTime::from_timestamp(ts, 0).map(|dt| dt.with_timezone(&Local).date_naive())
        })
        .unwrap_or(NaiveDate::MIN)
}

/// Calendar week starting Sunday at 00:00:00 in the local timezone up to `now`.
pub fn current_calendar_week_bounds(now: DateTime<Local>) -> (DateTime<Local>, DateTime<Local>) {
    let days_since_sunday = i64::from(now.weekday().num_days_from_sunday());
    let sunday_date = now.date_naive() - Duration::days(days_since_sunday);
    let naive_start = sunday_date.and_time(NaiveTime::MIN);
    let start = Local
        .from_local_datetime(&naive_start)
        .earliest()
        .unwrap_or_else(|| now - Duration::days(days_since_sunday));
    (start, now)
}

/// Rolling 30-day window ending at `now` (`now - 30 days` to `now`).
pub fn rolling_30_days_bounds(now: DateTime<Local>) -> (DateTime<Local>, DateTime<Local>) {
    (now - Duration::days(30), now)
}

pub fn app_data_dir() -> Result<PathBuf, String> {
    let base = dirs::data_local_dir()
        .ok_or_else(|| "Não foi possível resolver %LOCALAPPDATA%.".to_string())?;
    Ok(base.join("AIUsageMonitor"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Weekday;

    #[test]
    fn calendar_week_starts_sunday_midnight_local() {
        // Wednesday 2026-12-16 14:30:00 local -> Sunday 2026-12-13 00:00:00 local
        let wed = Local.with_ymd_and_hms(2026, 12, 16, 14, 30, 0).unwrap();
        let (start, end) = current_calendar_week_bounds(wed);
        assert_eq!(start.weekday(), Weekday::Sun);
        assert_eq!(start.date_naive(), chrono::NaiveDate::from_ymd_opt(2026, 12, 13).unwrap());
        assert_eq!(start.time(), NaiveTime::MIN);
        assert_eq!(end, wed);

        // Sunday 2026-12-13 00:05:00 local -> same Sunday 00:00:00
        let sun = Local.with_ymd_and_hms(2026, 12, 13, 0, 5, 0).unwrap();
        let (start_sun, _) = current_calendar_week_bounds(sun);
        assert_eq!(start_sun.date_naive(), chrono::NaiveDate::from_ymd_opt(2026, 12, 13).unwrap());
        assert_eq!(start_sun.time(), NaiveTime::MIN);

        // Saturday 2026-12-19 23:59:59 local -> Sunday 2026-12-13 00:00:00
        let sat = Local.with_ymd_and_hms(2026, 12, 19, 23, 59, 59).unwrap();
        let (start_sat, _) = current_calendar_week_bounds(sat);
        assert_eq!(start_sat.date_naive(), chrono::NaiveDate::from_ymd_opt(2026, 12, 13).unwrap());
    }

    #[test]
    fn deepseek_period_and_deduplication_work() {
        let db = Database::open_in_memory().unwrap();
        let now = Local.with_ymd_and_hms(2026, 12, 16, 12, 0, 0).unwrap();
        let (week_start, _) = current_calendar_week_bounds(now);

        // Event 1: inside current week (Sunday 00:01)
        let ev1 = DeepSeekUsageEvent {
            event_key: "proxy:chatcmpl-1".into(),
            source: "proxy".into(),
            occurred_at: (week_start + Duration::minutes(1)).timestamp(),
            model: "deepseek-chat".into(),
            input_tokens: 1000,
            output_tokens: 500,
            cache_read_tokens: 200,
            cache_write_tokens: 0,
            total_tokens: 1700,
            request_count: 1,
            request_id: Some("chatcmpl-1".into()),
        };
        assert_eq!(db.upsert_deepseek_event(&ev1).unwrap(), (true, false));
        // Duplicate retry/streaming chunk with same key should NOT duplicate!
        assert_eq!(db.upsert_deepseek_event(&ev1).unwrap(), (false, false));

        // Event 2: Saturday 23:59 before Sunday (NOT in current week, YES in last 30 days)
        let ev2 = DeepSeekUsageEvent {
            event_key: "proxy:chatcmpl-2".into(),
            source: "proxy".into(),
            occurred_at: (week_start - Duration::minutes(1)).timestamp(),
            model: "deepseek-reasoner".into(),
            input_tokens: 4000,
            output_tokens: 1000,
            cache_read_tokens: 0,
            cache_write_tokens: 0,
            total_tokens: 5000,
            request_count: 1,
            request_id: Some("chatcmpl-2".into()),
        };
        db.upsert_deepseek_event(&ev2).unwrap();

        // Event 3: 31 days ago (outside both windows)
        let ev3 = DeepSeekUsageEvent {
            event_key: "proxy:chatcmpl-3".into(),
            source: "proxy".into(),
            occurred_at: (now - Duration::days(31)).timestamp(),
            model: "deepseek-chat".into(),
            input_tokens: 9000,
            output_tokens: 1000,
            cache_read_tokens: 0,
            cache_write_tokens: 0,
            total_tokens: 10000,
            request_count: 1,
            request_id: Some("chatcmpl-3".into()),
        };
        db.upsert_deepseek_event(&ev3).unwrap();

        let (week, rolling) = db.query_deepseek_summaries(now, false).unwrap();
        assert_eq!(week.totals.total_tokens, 1700);
        assert_eq!(week.totals.request_count, 1);
        assert_eq!(rolling.totals.total_tokens, 6700);
        assert_eq!(rolling.totals.request_count, 2);
        assert_eq!(rolling.by_model.len(), 2);
    }

    #[test]
    fn reconciles_csv_and_claude_delegate_per_day_without_double_counting() {
        let db = Database::open_in_memory().unwrap();
        // Sunday 2026-12-20 12:00:00 local
        let now = Local.with_ymd_and_hms(2026, 12, 20, 12, 0, 0).unwrap();
        let dec15_midnight = Local.with_ymd_and_hms(2026, 12, 15, 0, 0, 0).unwrap().timestamp();
        let dec15_noon = Local.with_ymd_and_hms(2026, 12, 15, 12, 0, 0).unwrap().timestamp();
        let dec19_evening = Local.with_ymd_and_hms(2026, 12, 19, 18, 0, 0).unwrap().timestamp();
        let dec20_morning = Local.with_ymd_and_hms(2026, 12, 20, 11, 0, 0).unwrap().timestamp();

        // Dec 15: CSV has 1000 tokens / $0.10, claude_delegate ALSO has 1000 tokens / $0.10 -> must NOT double count!
        db.upsert_deepseek_event(&DeepSeekUsageEvent {
            event_key: "csv:dec15".into(),
            source: "csv".into(),
            occurred_at: dec15_midnight,
            model: "deepseek-flash".into(),
            input_tokens: 200,
            output_tokens: 100,
            cache_read_tokens: 700,
            cache_write_tokens: 0,
            total_tokens: 1000,
            request_count: 10,
            request_id: None,
        })
        .unwrap();
        db.upsert_deepseek_event(&DeepSeekUsageEvent {
            event_key: "claude_delegate:dec15".into(),
            source: "claude_delegate".into(),
            occurred_at: dec15_noon,
            model: "deepseek-flash".into(),
            input_tokens: 200,
            output_tokens: 100,
            cache_read_tokens: 700,
            cache_write_tokens: 0,
            total_tokens: 1000,
            request_count: 10,
            request_id: None,
        })
        .unwrap();
        db.upsert_deepseek_cost(&DeepSeekCostEvent {
            event_key: "csv:cost:dec15".into(),
            source: "csv".into(),
            occurred_at: dec15_midnight,
            model: "deepseek-flash".into(),
            wallet_type: "Paid".into(),
            cost: 0.10,
            currency: "USD".into(),
        })
        .unwrap();
        db.upsert_deepseek_cost(&DeepSeekCostEvent {
            event_key: "cost:claude_delegate:dec15".into(),
            source: "claude_delegate".into(),
            occurred_at: dec15_noon,
            model: "deepseek-flash".into(),
            wallet_type: "delegate".into(),
            cost: 0.10,
            currency: "USD".into(),
        })
        .unwrap();

        // Dec 19 (previous week, inside last 30 days): claude_delegate only -> 5000 tokens / $0.50
        db.upsert_deepseek_event(&DeepSeekUsageEvent {
            event_key: "claude_delegate:dec19".into(),
            source: "claude_delegate".into(),
            occurred_at: dec19_evening,
            model: "deepseek-flash".into(),
            input_tokens: 1000,
            output_tokens: 500,
            cache_read_tokens: 3500,
            cache_write_tokens: 0,
            total_tokens: 5000,
            request_count: 20,
            request_id: None,
        })
        .unwrap();
        db.upsert_deepseek_cost(&DeepSeekCostEvent {
            event_key: "cost:claude_delegate:dec19".into(),
            source: "claude_delegate".into(),
            occurred_at: dec19_evening,
            model: "deepseek-flash".into(),
            wallet_type: "delegate".into(),
            cost: 0.50,
            currency: "USD".into(),
        })
        .unwrap();

        // Dec 20 (today, current week): claude_delegate only -> 3000 tokens / $0.25
        db.upsert_deepseek_event(&DeepSeekUsageEvent {
            event_key: "claude_delegate:dec20".into(),
            source: "claude_delegate".into(),
            occurred_at: dec20_morning,
            model: "deepseek-flash".into(),
            input_tokens: 500,
            output_tokens: 200,
            cache_read_tokens: 2300,
            cache_write_tokens: 0,
            total_tokens: 3000,
            request_count: 15,
            request_id: None,
        })
        .unwrap();
        db.upsert_deepseek_cost(&DeepSeekCostEvent {
            event_key: "cost:claude_delegate:dec20".into(),
            source: "claude_delegate".into(),
            occurred_at: dec20_morning,
            model: "deepseek-flash".into(),
            wallet_type: "delegate".into(),
            cost: 0.25,
            currency: "USD".into(),
        })
        .unwrap();

        let (week, rolling) = db.query_deepseek_summaries(now, false).unwrap();
        // Current week = Dec 20 only
        assert_eq!(week.totals.total_tokens, 3000);
        assert_eq!(week.totals.request_count, 15);
        assert!((week.cost_total.unwrap() - 0.25).abs() < 1e-6);

        // Last 30 days = Dec 15 (1000, not 2000!) + Dec 19 (5000) + Dec 20 (3000) = 9000
        assert_eq!(rolling.totals.total_tokens, 9000);
        assert_eq!(rolling.totals.request_count, 45);
        assert!((rolling.cost_total.unwrap() - 0.85).abs() < 1e-6);
    }
}
