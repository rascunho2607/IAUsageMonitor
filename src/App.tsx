import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import {
  Maximize2,
  Minimize2,
  Monitor,
  Moon,
  RefreshCw,
  Settings,
  Sun,
  X,
} from "lucide-react";
import { useCallback, useEffect, useMemo, useState } from "react";
import { CompactSummaryView } from "./components/CompactSummaryView";
import { DeepSeekSection } from "./components/DeepSeekSection";
import { LanguagePickerModal } from "./components/LanguagePickerModal";
import { WindowMascotOverlay } from "./components/mascot/WindowMascotOverlay";
import { AppMark } from "./components/ProviderGlyphs";
import { SettingsView } from "./components/SettingsView";
import { SubscriptionRow } from "./components/SubscriptionRow";
import { getTranslations, LOCALE_MAP } from "./i18n";
import type {
  AppSettings,
  DashboardState,
  Language,
  SubscriptionProviderData,
} from "./types";
import { formatLastUpdated } from "./utils/format";

const DEFAULT_SETTINGS: AppSettings = {
  theme: "auto",
  language: "pt",
  languageSelected: false,
  compactMode: false,
  showRemainingQuota: false,
  enabledProviders: {
    chatgpt: true,
    claude: true,
    gemini: false,
    deepseek: false,
  },
  mascot: {
    mode: "disabled",
    speed: "normal",
    size: "medium",
    movementPaused: false,
    reactToCursor: true,
    reactToAppEvents: true,
    randomBehaviors: true,
    desktopX: null,
    desktopY: null,
  },
  autoRefresh: true,
  refreshIntervalSeconds: 300,
  startWithWindows: false,
  startMinimizedToTray: false,
  alwaysOnTop: false,
  deepseekProxyEnabled: true,
  deepseekProxyPort: 43118,
  deepseekIncludeOpencode: false,
  chatgptAuthPath: "",
  claudeAuthPath: "",
  geminiAuthPath: "",
};

export function App() {
  const [view, setView] = useState<"dashboard" | "settings">("dashboard");
  const [focusMascotSettings, setFocusMascotSettings] = useState(false);
  const [dashboard, setDashboard] = useState<DashboardState | null>(null);
  const [settings, setSettings] = useState<AppSettings>(DEFAULT_SETTINGS);
  const [settingsLoaded, setSettingsLoaded] = useState(false);
  const [systemTheme, setSystemTheme] = useState<"light" | "dark">("dark");
  const [, setTick] = useState(0);

  const lang: Language = settings.language ?? "pt";
  const t = getTranslations(lang);
  const showLanguageModal = settingsLoaded && !settings.languageSelected;
  const isCompactDashboard = settings.compactMode && view === "dashboard" && !showLanguageModal;

  const resolvedTheme: "light" | "dark" =
    settings.theme === "auto" ? systemTheme : settings.theme;

  // Apply resolved monochrome theme & HTML lang attribute
  useEffect(() => {
    document.documentElement.dataset.theme = resolvedTheme;
    document.documentElement.lang = LOCALE_MAP[lang];
    const win = getCurrentWindow();
    win.setTheme(settings.theme === "auto" ? null : resolvedTheme).catch(() => {});
  }, [resolvedTheme, settings.theme, lang]);

  // Synchronize native window size when toggling compact mode, settings, modal, or enabled providers
  useEffect(() => {
    if (!settingsLoaded) return;
    invoke("set_window_layout", {
      compactMode: settings.compactMode && !showLanguageModal,
      inSettings: view === "settings",
      chatgpt: settings.enabledProviders.chatgpt,
      claude: settings.enabledProviders.claude,
      gemini: settings.enabledProviders.gemini,
      deepseek: settings.enabledProviders.deepseek,
    }).catch(() => {});
  }, [
    settingsLoaded,
    settings.compactMode,
    showLanguageModal,
    view,
    settings.enabledProviders.chatgpt,
    settings.enabledProviders.claude,
    settings.enabledProviders.gemini,
    settings.enabledProviders.deepseek,
  ]);

  // Follow Windows appearance preference dynamically
  useEffect(() => {
    invoke<string>("get_system_theme")
      .then((th) => setSystemTheme(th === "light" ? "light" : "dark"))
      .catch(() => {
        const prefersDark = window.matchMedia("(prefers-color-scheme: dark)").matches;
        setSystemTheme(prefersDark ? "dark" : "light");
      });

    const mq = window.matchMedia("(prefers-color-scheme: dark)");
    const onMqChange = (e: MediaQueryListEvent) => {
      setSystemTheme(e.matches ? "dark" : "light");
    };
    mq.addEventListener("change", onMqChange);

    let unlistenWinTheme: (() => void) | undefined;
    getCurrentWindow()
      .onThemeChanged(({ payload }) => {
        setSystemTheme(payload === "light" ? "light" : "dark");
      })
      .then((fn) => {
        unlistenWinTheme = fn;
      })
      .catch(() => {});

    return () => {
      mq.removeEventListener("change", onMqChange);
      unlistenWinTheme?.();
    };
  }, []);

  // Load initial snapshot & settings + subscribe to Rust backend events
  useEffect(() => {
    invoke<DashboardState>("get_dashboard_state")
      .then(setDashboard)
      .catch(() => {});
    invoke<AppSettings>("get_settings")
      .then((s) => {
        setSettings(s);
        setSettingsLoaded(true);
      })
      .catch(() => {
        setSettingsLoaded(true);
      });

    let unlistenUsage: (() => void) | undefined;
    let unlistenSettings: (() => void) | undefined;
    let unlistenMascotSettings: (() => void) | undefined;
    let unlistenMascotOpen: (() => void) | undefined;

    listen<DashboardState>("usage-updated", (event) => {
      setDashboard(event.payload);
    }).then((fn) => {
      unlistenUsage = fn;
    });

    listen("open-settings", () => {
      setView("settings");
    }).then((fn) => {
      unlistenSettings = fn;
    });

    listen<AppSettings>("mascot-settings-updated", (event) => {
      setSettings(event.payload);
    }).then((fn) => {
      unlistenMascotSettings = fn;
    });

    listen("open-mascot-settings", () => {
      setView("settings");
      setFocusMascotSettings(true);
    }).then((fn) => {
      unlistenMascotOpen = fn;
    });

    return () => {
      unlistenUsage?.();
      unlistenSettings?.();
      unlistenMascotSettings?.();
      unlistenMascotOpen?.();
    };
  }, []);

  // Subtle 30s ticker so relative timestamps stay fresh without polling APIs
  useEffect(() => {
    const id = window.setInterval(() => setTick((tick) => tick + 1), 30_000);
    return () => window.clearInterval(id);
  }, []);

  const handleRefreshAll = useCallback(async () => {
    try {
      const updated = await invoke<DashboardState>("refresh_all");
      setDashboard(updated);
    } catch {
      // handled in provider error state
    }
  }, []);

  const handleRefreshProvider = useCallback(async (providerId: string) => {
    try {
      const updated = await invoke<DashboardState>("refresh_provider", {
        providerId,
      });
      setDashboard(updated);
    } catch {
      // ignore
    }
  }, []);

  const handleSaveSettings = useCallback(async (next: AppSettings) => {
    const saved = await invoke<AppSettings>("save_settings", {
      newSettings: next,
    });
    setSettings(saved);
  }, []);

  const handleConfirmFirstLanguage = useCallback(
    (chosen: Language) => {
      handleSaveSettings({
        ...settings,
        language: chosen,
        languageSelected: true,
      }).catch(() => {});
    },
    [settings, handleSaveSettings],
  );

  const toggleCompactMode = useCallback(() => {
    handleSaveSettings({ ...settings, compactMode: !settings.compactMode }).catch(
      () => {},
    );
  }, [settings, handleSaveSettings]);

  const cycleTheme = useCallback(() => {
    const order: AppSettings["theme"][] = ["auto", "light", "dark"];
    const nextTheme = order[(order.indexOf(settings.theme) + 1) % order.length];
    handleSaveSettings({ ...settings, theme: nextTheme }).catch(() => {});
  }, [settings, handleSaveSettings]);

  const handleHide = useCallback(() => {
    invoke("hide_to_tray").catch(() => {});
  }, []);

  const handleQuit = useCallback(() => {
    invoke("quit_app").catch(() => {});
  }, []);

  // Keyboard shortcuts: Ctrl+R refresh, Ctrl+M compact, Ctrl+, settings, Esc back/hide
  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if (showLanguageModal) return;
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "r") {
        e.preventDefault();
        handleRefreshAll();
      } else if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "m") {
        e.preventDefault();
        toggleCompactMode();
      } else if ((e.ctrlKey || e.metaKey) && e.key === ",") {
        e.preventDefault();
        setView((v) => (v === "settings" ? "dashboard" : "settings"));
      } else if (e.key === "Escape") {
        if (view === "settings") {
          setView("dashboard");
        } else {
          handleHide();
        }
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [showLanguageModal, handleRefreshAll, toggleCompactMode, handleHide, view]);

  const connectionSummary = useMemo(() => {
    const ep = settings.enabledProviders;
    if (!dashboard) {
      const total =
        Number(ep.chatgpt) +
        Number(ep.gemini) +
        Number(ep.claude) +
        Number(ep.deepseek);
      return { active: 0, total };
    }
    const statuses: string[] = [];
    if (ep.chatgpt) statuses.push(dashboard.chatgpt.status);
    if (ep.gemini) statuses.push(dashboard.gemini.status);
    if (ep.claude) statuses.push(dashboard.claude.status);
    if (ep.deepseek) statuses.push(dashboard.deepseek.status);

    const active = statuses.filter(
      (s) => s === "connected" || s === "local_only",
    ).length;
    return { active, total: statuses.length };
  }, [dashboard, settings.enabledProviders]);

  const enabledSubscriptions = useMemo<SubscriptionProviderData[]>(() => {
    if (!dashboard) return [];
    const list: SubscriptionProviderData[] = [];
    if (settings.enabledProviders.chatgpt) list.push(dashboard.chatgpt);
    if (settings.enabledProviders.gemini) list.push(dashboard.gemini);
    if (settings.enabledProviders.claude) list.push(dashboard.claude);
    return list;
  }, [dashboard, settings.enabledProviders]);

  const ThemeIcon =
    settings.theme === "light" ? Sun : settings.theme === "dark" ? Moon : Monitor;

  const themeTooltip =
    settings.theme === "light"
      ? t.themeLightTooltip
      : settings.theme === "dark"
        ? t.themeDarkTooltip
        : t.themeAutoTooltip;

  const CompactIcon = settings.compactMode ? Maximize2 : Minimize2;
  const compactTooltip = settings.compactMode
    ? t.compactExpandTooltip
    : t.compactCollapseTooltip;

  return (
    <div className={`app-shell ${isCompactDashboard ? "is-compact" : ""}`}>
      {/* Subtle top progress shimmer when refreshing */}
      <div
        className={`refresh-bar ${dashboard?.isRefreshing ? "is-active" : ""}`}
        aria-hidden="true"
      />

      {/* Custom minimal drag header */}
      <header className="app-header" data-tauri-drag-region>
        <div className="app-header__brand" data-tauri-drag-region>
          <AppMark size={isCompactDashboard ? 12 : 16} className="app-header__mark" />
          <span className="app-header__title" data-tauri-drag-region>
            {isCompactDashboard ? "AI Usage" : "AI Usage Monitor"}
          </span>
        </div>

        <div className="app-header__actions">
          <button
            type="button"
            className={`icon-btn ${dashboard?.isRefreshing ? "is-spinning" : ""}`}
            onClick={handleRefreshAll}
            title={t.refreshTooltip}
            aria-label={t.refreshTooltip}
          >
            <RefreshCw size={isCompactDashboard ? 10.5 : 13} />
          </button>

          <button
            type="button"
            className={`icon-btn ${settings.compactMode ? "is-active" : ""}`}
            onClick={toggleCompactMode}
            title={compactTooltip}
            aria-label={compactTooltip}
          >
            <CompactIcon size={isCompactDashboard ? 10.5 : 13} />
          </button>

          {!isCompactDashboard && (
            <button
              type="button"
              className="icon-btn"
              onClick={cycleTheme}
              title={themeTooltip}
              aria-label={themeTooltip}
            >
              <ThemeIcon size={13} />
            </button>
          )}

          <button
            type="button"
            className={`icon-btn ${view === "settings" ? "is-active" : ""}`}
            onClick={() =>
              setView((v) => (v === "settings" ? "dashboard" : "settings"))
            }
            title={t.settingsTooltip}
            aria-label={t.settingsTooltip}
          >
            <Settings size={isCompactDashboard ? 10.5 : 13} />
          </button>

          <button
            type="button"
            className="icon-btn"
            onClick={handleHide}
            title={t.hideTooltip}
            aria-label={t.hideTooltip}
          >
            <X size={isCompactDashboard ? 10.5 : 13} />
          </button>
        </div>
      </header>

      {/* Main Content */}
      {view === "settings" && dashboard ? (
        <SettingsView
          settings={settings}
          dashboard={dashboard}
          focusMascotSection={focusMascotSettings}
          onMascotFocusConsumed={() => setFocusMascotSettings(false)}
          onSaveSettings={handleSaveSettings}
          onDashboardChange={setDashboard}
          onBack={() => setView("dashboard")}
          onQuit={handleQuit}
        />
      ) : (
        <main className="app-main">
          {dashboard ? (
            isCompactDashboard ? (
              <CompactSummaryView
                dashboard={dashboard}
                lang={lang}
                enabled={settings.enabledProviders}
                showRemaining={settings.showRemainingQuota}
                onOpenSettings={() => setView("settings")}
              />
            ) : enabledSubscriptions.length === 0 &&
              !settings.enabledProviders.deepseek ? (
              <div className="surface-card empty-providers">
                <p className="empty-providers__text">{t.noActiveProviders}</p>
                <button
                  type="button"
                  className="text-action"
                  onClick={() => setView("settings")}
                >
                  {t.configureProviders}
                </button>
              </div>
            ) : (
              <>
                {enabledSubscriptions.length > 0 && (
                  <div className="surface-card subscriptions-group">
                    {enabledSubscriptions.map((prov) => (
                      <SubscriptionRow
                        key={prov.id}
                        data={prov}
                        lang={lang}
                        showRemaining={settings.showRemainingQuota}
                        isGlobalRefreshing={dashboard.isRefreshing}
                        onRefreshProvider={handleRefreshProvider}
                        onOpenSettings={() => setView("settings")}
                      />
                    ))}
                  </div>
                )}

                {settings.enabledProviders.deepseek && (
                  <DeepSeekSection
                    data={dashboard.deepseek}
                    lang={lang}
                    onRefresh={() => handleRefreshProvider("deepseek")}
                    onOpenSettings={() => setView("settings")}
                  />
                )}
              </>
            )
          ) : (
            <div className="surface-card loading-shell">
              <div className="skeleton-line skeleton-line--md" />
              <div className="skeleton-line skeleton-line--lg" />
              <div className="skeleton-line skeleton-line--bar" />
            </div>
          )}
        </main>
      )}

      {/* Minimal status footer */}
      <footer className="app-footer">
        <div className="app-footer__left">
          <span
            className={`status-dot ${
              connectionSummary.active > 0 ? "status-dot--solid" : "status-dot--muted"
            }`}
          />
          <span className="tabular-nums">
            {isCompactDashboard
              ? `${connectionSummary.active}/${connectionSummary.total}`
              : t.activeCount(connectionSummary.active, connectionSummary.total)}
          </span>
        </div>

        <div className="app-footer__right tabular-nums">
          {dashboard?.isRefreshing
            ? t.updating
            : formatLastUpdated(dashboard?.lastGlobalRefresh ?? null, lang)}
        </div>
      </footer>

      {/* Mode 1: In-window ghost mascot companion (default mode) */}
      {settingsLoaded &&
        settings.mascot.mode === "window" &&
        view === "dashboard" &&
        !showLanguageModal && (
          <WindowMascotOverlay
            settings={settings.mascot}
            theme={resolvedTheme}
            compact={isCompactDashboard}
          />
        )}

      {/* First-run language selection popup (asked in English, default Português) */}
      {showLanguageModal && (
        <LanguagePickerModal
          initialLanguage={lang}
          onConfirm={handleConfirmFirstLanguage}
        />
      )}
    </div>
  );
}

export default App;
