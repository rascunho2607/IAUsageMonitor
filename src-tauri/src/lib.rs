mod db;
mod models;
mod providers;
mod proxy;
mod secrets;
mod windows_integration;
mod windows_pet;

use chrono::Local;
use db::Database;
use models::{
    AppSettings, ConnectionStatus, CsvImportResult, CursorPoint, DashboardState, DeepSeekData,
    DeepSeekPeriodSummary, IntegrationDiagnostic, MonitorWorkArea, SubscriptionProviderData,
};
use proxy::ProxyManager;
use reqwest::Client;
use std::sync::Arc;
use std::time::Duration;
use tauri::image::Image;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{
    AppHandle, Emitter, LogicalSize, Manager, PhysicalPosition, Size, State, WebviewUrl,
    WebviewWindowBuilder, WindowEvent,
};
use tokio::sync::{Mutex, Notify};

struct AppState {
    db: Arc<Database>,
    client: Client,
    dashboard: Mutex<DashboardState>,
    settings: Mutex<AppSettings>,
    proxy: Arc<ProxyManager>,
    schedule_notify: Arc<Notify>,
}

fn empty_subscription(id: &str, name: &str, source: &str) -> SubscriptionProviderData {
    SubscriptionProviderData {
        id: id.into(),
        name: name.into(),
        plan_label: None,
        status: ConnectionStatus::Unconfigured,
        status_message: Some("Aguardando primeira consulta...".into()),
        source_description: source.into(),
        primary_window: None,
        weekly_window: None,
        extra_windows: Vec::new(),
        breakdown: Vec::new(),
        last_updated: None,
        stale: false,
        raw_error: None,
    }
}

fn initial_dashboard(db: &Database, settings: &AppSettings) -> DashboardState {
    let chatgpt = db
        .load_provider_snapshot("chatgpt")
        .ok()
        .flatten()
        .unwrap_or_else(|| empty_subscription("chatgpt", "ChatGPT Pro", "Sessão OAuth local (Codex CLI)"));
    let gemini = db
        .load_provider_snapshot("gemini")
        .ok()
        .flatten()
        .unwrap_or_else(|| empty_subscription("gemini", "Gemini AI Pro", "Sessão OAuth local (Gemini CLI)"));
    let claude = db
        .load_provider_snapshot("claude")
        .ok()
        .flatten()
        .unwrap_or_else(|| empty_subscription("claude", "Claude Pro", "Sessão OAuth local (Claude Code)"));

    let now = Local::now();
    let (current_week, last_30_days) = db
        .query_deepseek_summaries(now, settings.deepseek_include_opencode)
        .unwrap_or_else(|_| {
            let empty = DeepSeekPeriodSummary {
                period_start: now.to_rfc3339(),
                period_end: now.to_rfc3339(),
                totals: Default::default(),
                by_model: Vec::new(),
                cost_total: None,
                cost_currency: None,
            };
            (empty.clone(), empty)
        });

    let deepseek = DeepSeekData {
        status: if db.has_secret(providers::deepseek::SECRET_KEY_NAME) {
            ConnectionStatus::Connected
        } else {
            ConnectionStatus::LocalOnly
        },
        status_message: None,
        current_week,
        last_30_days,
        balance: None,
        has_api_key: db.has_secret(providers::deepseek::SECRET_KEY_NAME),
        proxy_enabled: settings.deepseek_proxy_enabled,
        proxy_running: false,
        proxy_url: format!("http://127.0.0.1:{}", settings.deepseek_proxy_port),
        include_opencode: settings.deepseek_include_opencode,
        capture_note: "Inicializando monitor DeepSeek...".into(),
        last_updated: None,
        raw_error: None,
    };

    DashboardState {
        chatgpt,
        gemini,
        claude,
        deepseek,
        last_global_refresh: None,
        is_refreshing: false,
    }
}

async fn perform_full_refresh(app: &AppHandle, state: &AppState) -> DashboardState {
    let previous = {
        let mut dash = state.dashboard.lock().await;
        dash.is_refreshing = true;
        let snapshot = dash.clone();
        let _ = app.emit("usage-updated", snapshot.clone());
        let _ = app.emit("mascot-app-event", "refresh_start");
        snapshot
    };

    let settings = state.settings.lock().await.clone();
    let enabled = &settings.enabled_providers;
    let proxy_running = state.proxy.is_running().await;

    let cached_chatgpt = state.db.load_provider_snapshot("chatgpt").ok().flatten();
    let cached_gemini = state.db.load_provider_snapshot("gemini").ok().flatten();
    let cached_claude = state.db.load_provider_snapshot("claude").ok().flatten();

    let chatgpt_fut = async {
        if enabled.chatgpt {
            let raw = providers::chatgpt::fetch(&state.client, &settings).await;
            let resolved = providers::fallback_with_snapshot(raw, cached_chatgpt);
            if resolved.status == ConnectionStatus::Connected {
                let _ = state.db.save_provider_snapshot(&resolved);
            }
            resolved
        } else {
            previous.chatgpt.clone()
        }
    };

    let gemini_fut = async {
        if enabled.gemini {
            let raw = providers::gemini::fetch(&state.client, &settings).await;
            let resolved = providers::fallback_with_snapshot(raw, cached_gemini);
            if resolved.status == ConnectionStatus::Connected {
                let _ = state.db.save_provider_snapshot(&resolved);
            }
            resolved
        } else {
            previous.gemini.clone()
        }
    };

    let claude_fut = async {
        if enabled.claude {
            let raw = providers::claude::fetch(&state.client, &settings).await;
            let resolved = providers::fallback_with_snapshot(raw, cached_claude);
            if resolved.status == ConnectionStatus::Connected {
                let _ = state.db.save_provider_snapshot(&resolved);
            }
            resolved
        } else {
            previous.claude.clone()
        }
    };

    let deepseek_fut = async {
        if enabled.deepseek {
            providers::deepseek::fetch(&state.client, &state.db, &settings, proxy_running).await
        } else {
            previous.deepseek.clone()
        }
    };

    let (chatgpt, gemini, claude, deepseek) =
        tokio::join!(chatgpt_fut, gemini_fut, claude_fut, deepseek_fut);

    let updated = DashboardState {
        chatgpt,
        gemini,
        claude,
        deepseek,
        last_global_refresh: Some(Local::now().to_rfc3339()),
        is_refreshing: false,
    };

    {
        let mut dash = state.dashboard.lock().await;
        *dash = updated.clone();
    }

    let has_error = (enabled.chatgpt
        && matches!(
            updated.chatgpt.status,
            ConnectionStatus::Error | ConnectionStatus::Expired | ConnectionStatus::Unavailable
        ))
        || (enabled.gemini
            && matches!(
                updated.gemini.status,
                ConnectionStatus::Error | ConnectionStatus::Expired | ConnectionStatus::Unavailable
            ))
        || (enabled.claude
            && matches!(
                updated.claude.status,
                ConnectionStatus::Error | ConnectionStatus::Expired | ConnectionStatus::Unavailable
            ))
        || (enabled.deepseek
            && matches!(
                updated.deepseek.status,
                ConnectionStatus::Error | ConnectionStatus::Expired | ConnectionStatus::Unavailable
            ));

    let _ = app.emit("usage-updated", updated.clone());
    let _ = app.emit(
        "mascot-app-event",
        if has_error {
            "refresh_error"
        } else {
            "refresh_success"
        },
    );
    updated
}

async fn refresh_deepseek_only(app: &AppHandle, state: &AppState) -> DashboardState {
    let settings = state.settings.lock().await.clone();
    let proxy_running = state.proxy.is_running().await;
    let deepseek = providers::deepseek::fetch(&state.client, &state.db, &settings, proxy_running).await;
    let updated = {
        let mut dash = state.dashboard.lock().await;
        dash.deepseek = deepseek;
        dash.clone()
    };
    let _ = app.emit("usage-updated", updated.clone());
    updated
}

fn position_popup_near_tray(window: &tauri::WebviewWindow) {
    if let Ok(Some(monitor)) = window.primary_monitor() {
        let scale = monitor.scale_factor();
        let screen = monitor.size();
        let pos = monitor.position();
        if let Ok(win_size) = window.outer_size() {
            let margin_x = (14.0 * scale) as i32;
            let taskbar_margin_y = (58.0 * scale) as i32;
            let x = pos.x + (screen.width as i32) - (win_size.width as i32) - margin_x;
            let y = pos.y + (screen.height as i32) - (win_size.height as i32) - taskbar_margin_y;
            let clamped_x = x.max(pos.x + 8);
            let clamped_y = y.max(pos.y + 8);
            let _ = window.set_position(PhysicalPosition::new(clamped_x, clamped_y));
        }
    }
}

fn pet_logical_dimensions(size: &str) -> (f64, f64) {
    match size {
        "small" => (76.0, 84.0),
        "large" => (116.0, 128.0),
        _ => (94.0, 104.0),
    }
}

fn sync_pet_window(app: &AppHandle, settings: &AppSettings) {
    if settings.mascot.mode != "desktop" {
        if let Some(pet_win) = app.get_webview_window("mascot-pet") {
            let _ = pet_win.destroy();
        }
        return;
    }

    let (lw, lh) = pet_logical_dimensions(&settings.mascot.size);
    let areas = windows_pet::enumerate_work_areas();

    if let Some(pet_win) = app.get_webview_window("mascot-pet") {
        let _ = pet_win.set_size(Size::Logical(LogicalSize::new(lw, lh)));
        #[cfg(windows)]
        if let Ok(hwnd) = pet_win.hwnd() {
            windows_pet::show_pet_window_no_activate(hwnd.0 as isize);
            return;
        }
        let _ = pet_win.show();
        return;
    }

    let builder = WebviewWindowBuilder::new(
        app,
        "mascot-pet",
        WebviewUrl::App("index.html?window=pet".into()),
    )
    .title("AI Usage Mascot")
    .inner_size(lw, lh)
    .resizable(false)
    .decorations(false)
    .transparent(true)
    .shadow(false)
    .always_on_top(true)
    .skip_taskbar(true)
    .focused(false)
    .visible(true);

    if let Ok(pet_win) = builder.build() {
        let scale = pet_win
            .current_monitor()
            .ok()
            .flatten()
            .map(|m| m.scale_factor())
            .unwrap_or(1.0);
        let pw = (lw * scale).round() as i32;
        let ph = (lh * scale).round() as i32;

        let (start_x, start_y) = match (settings.mascot.desktop_x, settings.mascot.desktop_y) {
            (Some(x), Some(y)) => windows_pet::clamp_to_work_areas(x, y, pw, ph, &areas),
            _ => {
                let primary = areas
                    .iter()
                    .find(|m| m.is_primary)
                    .or_else(|| areas.first());
                match primary {
                    Some(m) => (m.right - pw - 60, m.bottom - ph),
                    None => (400, 400),
                }
            }
        };

        #[cfg(windows)]
        if let Ok(hwnd) = pet_win.hwnd() {
            let h = hwnd.0 as isize;
            windows_pet::enforce_pet_window_styles(h);
            windows_pet::move_window_no_activate(h, start_x, start_y);
            let pet_clone = pet_win.clone();
            tauri::async_runtime::spawn(async move {
                tokio::time::sleep(Duration::from_millis(350)).await;
                if let Ok(h2) = pet_clone.hwnd() {
                    windows_pet::enforce_pet_window_styles(h2.0 as isize);
                }
            });
            return;
        }

        let _ = pet_win.set_position(PhysicalPosition::new(start_x, start_y));
    }
}

fn build_pet_context_menu(
    app: &AppHandle,
    lang: &str,
    paused: bool,
) -> tauri::Result<Menu<tauri::Wry>> {
    let (back_lbl, toggle_lbl, open_lbl, cfg_lbl, hide_lbl) = match lang {
        "en" => (
            "Return inside app",
            if paused {
                "Resume movement"
            } else {
                "Pause movement"
            },
            "Open AI Usage Monitor",
            "Mascot settings",
            "Hide mascot",
        ),
        "es" => (
            "Volver dentro de la app",
            if paused {
                "Reanudar movimiento"
            } else {
                "Pausar movimiento"
            },
            "Abrir AI Usage Monitor",
            "Configuración de la mascota",
            "Ocultar mascota",
        ),
        _ => (
            "Voltar para dentro do aplicativo",
            if paused {
                "Continuar movimentação"
            } else {
                "Pausar movimentação"
            },
            "Abrir AI Usage Monitor",
            "Configurações do mascote",
            "Esconder o mascote",
        ),
    };

    let back_item = MenuItem::with_id(app, "pet_return_window", back_lbl, true, None::<&str>)?;
    let pause_item = MenuItem::with_id(app, "pet_toggle_pause", toggle_lbl, true, None::<&str>)?;
    let open_item = MenuItem::with_id(app, "pet_open_app", open_lbl, true, None::<&str>)?;
    let cfg_item = MenuItem::with_id(app, "pet_open_settings", cfg_lbl, true, None::<&str>)?;
    let sep = PredefinedMenuItem::separator(app)?;
    let hide_item = MenuItem::with_id(app, "pet_hide", hide_lbl, true, None::<&str>)?;

    Menu::with_items(
        app,
        &[&back_item, &pause_item, &open_item, &cfg_item, &sep, &hide_item],
    )
}

#[tauri::command]
fn get_monitor_work_areas() -> Vec<MonitorWorkArea> {
    windows_pet::enumerate_work_areas()
}

#[tauri::command]
fn get_cursor_position() -> Option<CursorPoint> {
    windows_pet::get_cursor_position()
}

#[tauri::command]
fn get_pet_rect(app: AppHandle) -> Option<(i32, i32, i32, i32)> {
    let pet_win = app.get_webview_window("mascot-pet")?;
    #[cfg(windows)]
    if let Ok(hwnd) = pet_win.hwnd() {
        return windows_pet::get_window_rect(hwnd.0 as isize);
    }
    let pos = pet_win.outer_position().ok()?;
    let size = pet_win.outer_size().ok()?;
    Some((pos.x, pos.y, size.width as i32, size.height as i32))
}

#[tauri::command]
fn move_pet_window(app: AppHandle, x: i32, y: i32) {
    if let Some(pet_win) = app.get_webview_window("mascot-pet") {
        let (pw, ph) = pet_win
            .outer_size()
            .map(|s| (s.width as i32, s.height as i32))
            .unwrap_or((94, 104));
        let areas = windows_pet::enumerate_work_areas();
        let (cx, cy) = windows_pet::clamp_to_work_areas(x, y, pw, ph, &areas);

        #[cfg(windows)]
        if let Ok(hwnd) = pet_win.hwnd() {
            windows_pet::move_window_no_activate(hwnd.0 as isize, cx, cy);
            return;
        }
        let _ = pet_win.set_position(PhysicalPosition::new(cx, cy));
    }
}

#[tauri::command]
async fn save_pet_position(state: State<'_, AppState>, x: i32, y: i32) -> Result<(), String> {
    let updated = {
        let mut s = state.settings.lock().await;
        s.mascot.desktop_x = Some(x);
        s.mascot.desktop_y = Some(y);
        s.clone()
    };
    state.db.save_settings(&updated)
}

#[tauri::command]
async fn show_pet_context_menu(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let (lang, paused) = {
        let s = state.settings.lock().await;
        (s.language.clone(), s.mascot.movement_paused)
    };
    if let Some(pet_win) = app.get_webview_window("mascot-pet") {
        let menu = build_pet_context_menu(&app, &lang, paused).map_err(|e| e.to_string())?;
        pet_win.popup_menu(&menu).map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn show_popup(app: &AppHandle, open_settings: bool) {
    if let Some(win) = app.get_webview_window("main") {
        let was_visible = win.is_visible().unwrap_or(false);
        if !was_visible {
            position_popup_near_tray(&win);
            let _ = win.show();
        }
        let _ = win.unminimize();
        let _ = win.set_focus();
        if open_settings {
            let _ = app.emit("open-settings", ());
        }
    }
}

fn toggle_popup(app: &AppHandle) {
    if let Some(win) = app.get_webview_window("main") {
        let is_visible = win.is_visible().unwrap_or(false);
        let is_focused = win.is_focused().unwrap_or(false);
        if is_visible && is_focused {
            let _ = win.hide();
        } else {
            position_popup_near_tray(&win);
            let _ = win.show();
            let _ = win.unminimize();
            let _ = win.set_focus();
        }
    }
}

// --- Tauri IPC Commands ---

#[tauri::command]
async fn get_dashboard_state(state: State<'_, AppState>) -> Result<DashboardState, String> {
    Ok(state.dashboard.lock().await.clone())
}

#[tauri::command]
async fn refresh_all(app: AppHandle, state: State<'_, AppState>) -> Result<DashboardState, String> {
    Ok(perform_full_refresh(&app, &state).await)
}

#[tauri::command]
async fn refresh_provider(
    app: AppHandle,
    state: State<'_, AppState>,
    provider_id: String,
) -> Result<DashboardState, String> {
    let settings = state.settings.lock().await.clone();
    match provider_id.as_str() {
        "chatgpt" => {
            let cached = state.db.load_provider_snapshot("chatgpt").ok().flatten();
            let res = providers::fallback_with_snapshot(
                providers::chatgpt::fetch(&state.client, &settings).await,
                cached,
            );
            if res.status == ConnectionStatus::Connected {
                let _ = state.db.save_provider_snapshot(&res);
            }
            let mut dash = state.dashboard.lock().await;
            dash.chatgpt = res;
            let out = dash.clone();
            let _ = app.emit("usage-updated", out.clone());
            Ok(out)
        }
        "gemini" => {
            let cached = state.db.load_provider_snapshot("gemini").ok().flatten();
            let res = providers::fallback_with_snapshot(
                providers::gemini::fetch(&state.client, &settings).await,
                cached,
            );
            if res.status == ConnectionStatus::Connected {
                let _ = state.db.save_provider_snapshot(&res);
            }
            let mut dash = state.dashboard.lock().await;
            dash.gemini = res;
            let out = dash.clone();
            let _ = app.emit("usage-updated", out.clone());
            Ok(out)
        }
        "claude" => {
            let cached = state.db.load_provider_snapshot("claude").ok().flatten();
            let res = providers::fallback_with_snapshot(
                providers::claude::fetch(&state.client, &settings).await,
                cached,
            );
            if res.status == ConnectionStatus::Connected {
                let _ = state.db.save_provider_snapshot(&res);
            }
            let mut dash = state.dashboard.lock().await;
            dash.claude = res;
            let out = dash.clone();
            let _ = app.emit("usage-updated", out.clone());
            Ok(out)
        }
        "deepseek" => Ok(refresh_deepseek_only(&app, &state).await),
        _ => Err("Provedor desconhecido.".into()),
    }
}

#[tauri::command]
async fn get_settings(state: State<'_, AppState>) -> Result<AppSettings, String> {
    let mut s = state.settings.lock().await.clone();
    s.start_with_windows = windows_integration::is_start_with_windows_enabled();
    Ok(s)
}

fn apply_window_layout(
    window: &tauri::WebviewWindow,
    settings: &AppSettings,
    in_settings: bool,
) {
    let ep = &settings.enabled_providers;
    let sub_count = u32::from(ep.chatgpt) + u32::from(ep.gemini) + u32::from(ep.claude);
    let has_ds = ep.deepseek;
    let total_enabled = sub_count + u32::from(has_ds);

    let (w, h, min_w, min_h) = if in_settings {
        (428.0_f64, 620.0_f64, 376.0_f64, 480.0_f64)
    } else if settings.compact_mode {
        // Micro-compact HUD mode: ~82% smaller area than standard 428x708 window
        let height = if total_enabled == 0 {
            122.0
        } else {
            // Header (28) + padding (14) + sub rows (47 each) + ds row (47) + gap (5) + footer (20)
            let subs_h = if sub_count > 0 {
                (sub_count as f64) * 47.0 + 4.0
            } else {
                0.0
            };
            let ds_h = if has_ds { 47.0 } else { 0.0 };
            let gap = if sub_count > 0 && has_ds { 5.0 } else { 0.0 };
            (28.0 + 14.0 + subs_h + gap + ds_h + 20.0).clamp(124.0, 280.0)
        };
        (246.0, height, 232.0, 116.0)
    } else {
        // Standard mode: adapts cleanly to enabled providers without dead space
        let height = if total_enabled == 0 {
            280.0
        } else {
            let subs_h = if sub_count > 0 {
                (sub_count as f64) * 140.0 + 4.0
            } else {
                0.0
            };
            let ds_h = if has_ds { 206.0 } else { 0.0 };
            let gap = if sub_count > 0 && has_ds { 10.0 } else { 0.0 };
            (42.0 + 24.0 + subs_h + gap + ds_h + 28.0).clamp(320.0, 708.0)
        };
        (428.0, height, 376.0, 260.0)
    };

    let _ = window.set_min_size(Some(Size::Logical(LogicalSize::new(min_w, min_h))));
    let _ = window.set_size(Size::Logical(LogicalSize::new(w, h)));
}

#[tauri::command]
fn set_window_layout(
    app: AppHandle,
    compact_mode: bool,
    in_settings: bool,
    chatgpt: bool,
    claude: bool,
    gemini: bool,
    deepseek: bool,
) {
    if let Some(win) = app.get_webview_window("main") {
        let mut temp = AppSettings::default();
        temp.compact_mode = compact_mode;
        temp.enabled_providers = models::EnabledProviders {
            chatgpt,
            claude,
            gemini,
            deepseek,
        };
        apply_window_layout(&win, &temp, in_settings);
        position_popup_near_tray(&win);
    }
}

fn build_tray_menu(app: &AppHandle, lang: &str) -> tauri::Result<Menu<tauri::Wry>> {
    let (open_lbl, refresh_lbl, settings_lbl, quit_lbl) = match lang {
        "en" => ("Open panel", "Refresh now", "Settings", "Quit"),
        "es" => ("Abrir panel", "Actualizar ahora", "Configuración", "Salir"),
        _ => ("Abrir painel", "Atualizar agora", "Configurações", "Sair"),
    };

    let open_item = MenuItem::with_id(app, "open", open_lbl, true, None::<&str>)?;
    let refresh_item = MenuItem::with_id(app, "refresh", refresh_lbl, true, None::<&str>)?;
    let settings_item = MenuItem::with_id(app, "settings", settings_lbl, true, None::<&str>)?;
    let sep = PredefinedMenuItem::separator(app)?;
    let quit_item = MenuItem::with_id(app, "quit", quit_lbl, true, None::<&str>)?;

    Menu::with_items(
        app,
        &[&open_item, &refresh_item, &settings_item, &sep, &quit_item],
    )
}

#[tauri::command]
async fn save_settings(
    app: AppHandle,
    state: State<'_, AppState>,
    mut new_settings: AppSettings,
) -> Result<AppSettings, String> {
    // Clamp refresh interval between 60s and 3600s to protect provider rate limits
    new_settings.refresh_interval_seconds = new_settings.refresh_interval_seconds.clamp(60, 3600);
    if new_settings.deepseek_proxy_port < 1024 {
        new_settings.deepseek_proxy_port = 43118;
    }
    if !matches!(new_settings.language.as_str(), "pt" | "en" | "es") {
        new_settings.language = "pt".to_string();
    }

    windows_integration::set_start_with_windows(new_settings.start_with_windows)?;
    state.db.save_settings(&new_settings)?;

    if let Some(win) = app.get_webview_window("main") {
        let _ = win.set_always_on_top(new_settings.always_on_top);
    }

    if let Some(tray) = app.tray_by_id("main-tray") {
        if let Ok(menu) = build_tray_menu(&app, &new_settings.language) {
            let _ = tray.set_menu(Some(menu));
        }
    }

    sync_pet_window(&app, &new_settings);
    let _ = app.emit("mascot-settings-updated", new_settings.clone());

    let prev_enabled = {
        let mut guard = state.settings.lock().await;
        let prev = guard.enabled_providers.clone();
        *guard = new_settings.clone();
        prev
    };

    let proxy_should_run =
        new_settings.enabled_providers.deepseek && new_settings.deepseek_proxy_enabled;
    let app_clone = app.clone();
    let _ = state
        .proxy
        .sync_state(
            proxy_should_run,
            new_settings.deepseek_proxy_port,
            state.client.clone(),
            state.db.clone(),
            Arc::new(move || {
                let app_handle = app_clone.clone();
                tauri::async_runtime::spawn(async move {
                    let st = app_handle.state::<AppState>();
                    let _ = refresh_deepseek_only(&app_handle, &st).await;
                });
            }),
        )
        .await;

    state.schedule_notify.notify_one();

    // If any provider was just enabled, refresh enabled providers immediately in background
    let newly_enabled = (new_settings.enabled_providers.chatgpt && !prev_enabled.chatgpt)
        || (new_settings.enabled_providers.claude && !prev_enabled.claude)
        || (new_settings.enabled_providers.gemini && !prev_enabled.gemini)
        || (new_settings.enabled_providers.deepseek && !prev_enabled.deepseek);

    if newly_enabled {
        let app_ref = app.clone();
        tauri::async_runtime::spawn(async move {
            let st = app_ref.state::<AppState>();
            perform_full_refresh(&app_ref, &st).await;
        });
    } else if new_settings.enabled_providers.deepseek {
        let _ = refresh_deepseek_only(&app, &state).await;
    }

    Ok(new_settings)
}

#[tauri::command]
async fn set_deepseek_api_key(
    app: AppHandle,
    state: State<'_, AppState>,
    api_key: String,
) -> Result<DashboardState, String> {
    state
        .db
        .set_secret(providers::deepseek::SECRET_KEY_NAME, &api_key)?;
    Ok(refresh_deepseek_only(&app, &state).await)
}

#[tauri::command]
async fn clear_deepseek_api_key(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<DashboardState, String> {
    state
        .db
        .set_secret(providers::deepseek::SECRET_KEY_NAME, "")?;
    Ok(refresh_deepseek_only(&app, &state).await)
}

#[tauri::command]
async fn import_deepseek_csv(
    app: AppHandle,
    state: State<'_, AppState>,
    csv_content: String,
) -> Result<CsvImportResult, String> {
    let result = providers::deepseek::import_csv_content(&state.db, &csv_content)?;
    let _ = refresh_deepseek_only(&app, &state).await;
    Ok(result)
}

#[tauri::command]
async fn get_diagnostics(
    state: State<'_, AppState>,
) -> Result<Vec<IntegrationDiagnostic>, String> {
    let settings = state.settings.lock().await.clone();
    let dash = state.dashboard.lock().await.clone();
    Ok(vec![
        providers::chatgpt::diagnostic(&settings, &dash.chatgpt),
        providers::gemini::diagnostic(&settings, &dash.gemini),
        providers::claude::diagnostic(&settings, &dash.claude),
        providers::deepseek::diagnostic(&settings, &dash.deepseek),
    ])
}

#[tauri::command]
fn get_system_theme() -> String {
    windows_integration::get_windows_system_theme().to_string()
}

#[tauri::command]
fn hide_to_tray(app: AppHandle) {
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.hide();
    }
}

#[tauri::command]
fn quit_app(app: AppHandle) {
    app.exit(0);
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let db = Arc::new(Database::open_default().expect("Failed to open SQLite database"));
    let mut settings = db.load_settings().unwrap_or_default();
    settings.start_with_windows = windows_integration::is_start_with_windows_enabled();

    let client = Client::builder()
        .timeout(Duration::from_secs(20))
        .connect_timeout(Duration::from_secs(10))
        .build()
        .expect("Failed to create HTTP client");

    let dashboard = initial_dashboard(&db, &settings);
    let start_minimized = settings.start_minimized_to_tray
        || std::env::args().any(|a| a == "--autostart" || a == "--minimized");

    let initial_layout_settings = settings.clone();
    let app_state = AppState {
        db,
        client,
        dashboard: Mutex::new(dashboard),
        settings: Mutex::new(settings),
        proxy: Arc::new(ProxyManager::new()),
        schedule_notify: Arc::new(Notify::new()),
    };

    tauri::Builder::default()
        .manage(app_state)
        .setup(move |app| {
            // Configure main popup window visibility, initial layout size & close-to-tray behavior
            if let Some(win) = app.get_webview_window("main") {
                let _ = win.set_skip_taskbar(true);
                apply_window_layout(&win, &initial_layout_settings, false);
                let _ = win.set_always_on_top(initial_layout_settings.always_on_top);
                if start_minimized {
                    let _ = win.hide();
                } else {
                    position_popup_near_tray(&win);
                    let _ = win.show();
                    let _ = win.set_focus();
                }

                let win_clone = win.clone();
                win.on_window_event(move |event| {
                    if let WindowEvent::CloseRequested { api, .. } = event {
                        api.prevent_close();
                        let _ = win_clone.hide();
                    }
                });
            }

            // Build Windows system tray icon + localized menu
            let tray_menu = build_tray_menu(app.handle(), &initial_layout_settings.language)?;

            let tray_icon = Image::from_bytes(include_bytes!("../icons/tray.png"))
                .expect("Failed to load tray icon");

            let _tray = TrayIconBuilder::with_id("main-tray")
                .icon(tray_icon)
                .tooltip("AI Usage Monitor")
                .menu(&tray_menu)
                .show_menu_on_left_click(false)
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        toggle_popup(tray.app_handle());
                    }
                })
                .build(app)?;

            // Handle both tray menu and desktop-pet context menu events globally
            app.on_menu_event(|app, event| match event.id.as_ref() {
                "open" | "pet_open_app" => show_popup(app, false),
                "settings" => show_popup(app, true),
                "pet_open_settings" => {
                    show_popup(app, true);
                    let _ = app.emit("open-mascot-settings", ());
                }
                "refresh" => {
                    let handle = app.clone();
                    tauri::async_runtime::spawn(async move {
                        let st = handle.state::<AppState>();
                        perform_full_refresh(&handle, &st).await;
                    });
                }
                "pet_return_window" => {
                    let handle = app.clone();
                    tauri::async_runtime::spawn(async move {
                        let st = handle.state::<AppState>();
                        let updated = {
                            let mut s = st.settings.lock().await;
                            s.mascot.mode = "window".into();
                            s.clone()
                        };
                        let _ = st.db.save_settings(&updated);
                        sync_pet_window(&handle, &updated);
                        let _ = handle.emit("mascot-settings-updated", updated);
                        show_popup(&handle, false);
                    });
                }
                "pet_toggle_pause" => {
                    let handle = app.clone();
                    tauri::async_runtime::spawn(async move {
                        let st = handle.state::<AppState>();
                        let updated = {
                            let mut s = st.settings.lock().await;
                            s.mascot.movement_paused = !s.mascot.movement_paused;
                            s.clone()
                        };
                        let _ = st.db.save_settings(&updated);
                        let _ = handle.emit("mascot-settings-updated", updated);
                    });
                }
                "pet_hide" => {
                    let handle = app.clone();
                    tauri::async_runtime::spawn(async move {
                        let st = handle.state::<AppState>();
                        let updated = {
                            let mut s = st.settings.lock().await;
                            s.mascot.mode = "disabled".into();
                            s.clone()
                        };
                        let _ = st.db.save_settings(&updated);
                        sync_pet_window(&handle, &updated);
                        let _ = handle.emit("mascot-settings-updated", updated);
                    });
                }
                "quit" => app.exit(0),
                _ => {}
            });

            // Spawn desktop pet window immediately if saved mode is "desktop"
            sync_pet_window(app.handle(), &initial_layout_settings);

            // Start DeepSeek local proxy (if enabled) + initial fetch + auto-refresh loop
            let handle = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                let st = handle.state::<AppState>();
                let initial_settings = st.settings.lock().await.clone();

                let notify_handle = handle.clone();
                let proxy_should_run = initial_settings.enabled_providers.deepseek
                    && initial_settings.deepseek_proxy_enabled;
                let _ = st
                    .proxy
                    .sync_state(
                        proxy_should_run,
                        initial_settings.deepseek_proxy_port,
                        st.client.clone(),
                        st.db.clone(),
                        Arc::new(move || {
                            let h = notify_handle.clone();
                            tauri::async_runtime::spawn(async move {
                                let state_ref = h.state::<AppState>();
                                let _ = refresh_deepseek_only(&h, &state_ref).await;
                            });
                        }),
                    )
                    .await;

                // Initial background fetch right after startup
                perform_full_refresh(&handle, &st).await;

                // Continuous low-overhead auto-refresh scheduler
                loop {
                    let (auto, interval) = {
                        let s = st.settings.lock().await;
                        (s.auto_refresh, s.refresh_interval_seconds.clamp(60, 3600))
                    };

                    if auto {
                        tokio::select! {
                            _ = tokio::time::sleep(Duration::from_secs(interval)) => {
                                perform_full_refresh(&handle, &st).await;
                            }
                            _ = st.schedule_notify.notified() => {}
                        }
                    } else {
                        st.schedule_notify.notified().await;
                    }
                }
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_dashboard_state,
            refresh_all,
            refresh_provider,
            get_settings,
            save_settings,
            set_deepseek_api_key,
            clear_deepseek_api_key,
            import_deepseek_csv,
            get_diagnostics,
            get_system_theme,
            set_window_layout,
            get_monitor_work_areas,
            get_cursor_position,
            get_pet_rect,
            move_pet_window,
            save_pet_position,
            show_pet_context_menu,
            hide_to_tray,
            quit_app,
        ])
        .run(tauri::generate_context!())
        .expect("error while running AI Usage Monitor");
}
