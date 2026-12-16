import { invoke } from "@tauri-apps/api/core";
import { ArrowLeft, Check, Copy, KeyRound, Trash2, Upload } from "lucide-react";
import { useEffect, useRef, useState } from "react";
import { getTranslations } from "../i18n";
import type {
  AppSettings,
  CsvImportResult,
  DashboardState,
  IntegrationDiagnostic,
  Language,
} from "../types";
import { formatLastUpdated, statusLabel } from "../utils/format";

interface SettingsViewProps {
  settings: AppSettings;
  dashboard: DashboardState;
  focusMascotSection?: boolean;
  onMascotFocusConsumed?: () => void;
  onSaveSettings: (next: AppSettings) => Promise<void>;
  onDashboardChange: (next: DashboardState) => void;
  onBack: () => void;
  onQuit: () => void;
}

const INTERVAL_OPTIONS = [
  { label: "1 min", value: 60 },
  { label: "2 min", value: 120 },
  { label: "5 min", value: 300 },
  { label: "10 min", value: 600 },
  { label: "15 min", value: 900 },
];

const LANGUAGE_CHOICES: { id: Language; label: string }[] = [
  { id: "pt", label: "Português" },
  { id: "en", label: "English" },
  { id: "es", label: "Español" },
];

export function SettingsView({
  settings,
  dashboard,
  focusMascotSection,
  onMascotFocusConsumed,
  onSaveSettings,
  onDashboardChange,
  onBack,
  onQuit,
}: SettingsViewProps) {
  const [draft, setDraft] = useState<AppSettings>(settings);
  const [saving, setSaving] = useState(false);
  const [apiKeyInput, setApiKeyInput] = useState("");
  const [apiKeyFeedback, setApiKeyFeedback] = useState<string | null>(null);
  const [csvFeedback, setCsvFeedback] = useState<string | null>(null);
  const [copiedProxy, setCopiedProxy] = useState(false);
  const [diagnostics, setDiagnostics] = useState<IntegrationDiagnostic[]>([]);
  const [showAdvancedPaths, setShowAdvancedPaths] = useState(false);
  const fileInputRef = useRef<HTMLInputElement | null>(null);
  const mascotSectionRef = useRef<HTMLDivElement | null>(null);

  const lang = draft.language;
  const t = getTranslations(lang);

  useEffect(() => {
    setDraft(settings);
  }, [settings]);

  useEffect(() => {
    if (focusMascotSection && mascotSectionRef.current) {
      mascotSectionRef.current.scrollIntoView({ behavior: "smooth", block: "start" });
      onMascotFocusConsumed?.();
    }
  }, [focusMascotSection, onMascotFocusConsumed]);

  useEffect(() => {
    invoke<IntegrationDiagnostic[]>("get_diagnostics")
      .then(setDiagnostics)
      .catch(() => {});
  }, [dashboard]);

  const commit = async (next: AppSettings) => {
    setDraft(next);
    setSaving(true);
    try {
      await onSaveSettings(next);
    } finally {
      setSaving(false);
    }
  };

  const handleSaveApiKey = async () => {
    if (!apiKeyInput.trim()) return;
    setApiKeyFeedback(t.apiKeySaving);
    try {
      const updated = await invoke<DashboardState>("set_deepseek_api_key", {
        apiKey: apiKeyInput.trim(),
      });
      onDashboardChange(updated);
      setApiKeyInput("");
      setApiKeyFeedback(t.apiKeySaved);
      setTimeout(() => setApiKeyFeedback(null), 2600);
    } catch (err) {
      setApiKeyFeedback(String(err));
    }
  };

  const handleClearApiKey = async () => {
    try {
      const updated = await invoke<DashboardState>("clear_deepseek_api_key");
      onDashboardChange(updated);
      setApiKeyFeedback(t.apiKeyRemoved);
      setTimeout(() => setApiKeyFeedback(null), 2200);
    } catch (err) {
      setApiKeyFeedback(String(err));
    }
  };

  const handleCsvFiles = async (files: FileList) => {
    setCsvFeedback(t.importingCsv);
    const summaries: string[] = [];
    try {
      for (const file of Array.from(files)) {
        const text = await file.text();
        const res = await invoke<CsvImportResult>("import_deepseek_csv", {
          csvContent: text,
        });
        const label =
          res.kind === "amount"
            ? t.csvKindAmount
            : res.kind === "cost"
              ? t.csvKindCost
              : t.csvKindGeneric;
        const parts: string[] = [];
        if (res.imported > 0) parts.push(t.csvNewCount(res.imported));
        if (res.updated > 0) parts.push(t.csvUpdatedCount(res.updated));
        if (res.skippedDuplicates > 0) parts.push(t.csvSameCount(res.skippedDuplicates));
        if (parts.length === 0) parts.push(t.csvZeroRecords);
        summaries.push(`${label}: ${parts.join(", ")}`);
      }
      setCsvFeedback(summaries.join(" · "));
      const refreshed = await invoke<DashboardState>("get_dashboard_state");
      onDashboardChange(refreshed);
    } catch (err) {
      setCsvFeedback(String(err));
    }
  };

  const copyProxyUrl = async () => {
    try {
      await navigator.clipboard.writeText(dashboard.deepseek.proxyUrl);
      setCopiedProxy(true);
      setTimeout(() => setCopiedProxy(false), 1500);
    } catch {
      // ignore
    }
  };

  const localizedDiagNote = (id: string, fallback: string) => {
    if (id === "chatgpt") return t.diagNotes.chatgpt;
    if (id === "claude") return t.diagNotes.claude;
    if (id === "gemini") return t.diagNotes.gemini;
    if (id === "deepseek") return t.diagNotes.deepseek;
    return fallback;
  };

  return (
    <div className="settings-view">
      <div className="settings-subheader">
        <button type="button" className="back-btn" onClick={onBack}>
          <ArrowLeft size={13} />
          <span>{t.backToPanel}</span>
        </button>
        {saving && <span className="saving-tag">{t.saving}</span>}
      </div>

      <div className="settings-scroll">
        {/* Appearance & Language */}
        <div className="settings-group">
          <h3 className="settings-group__title">{t.sectionAppearance}</h3>
          <div className="surface-card settings-card">
            <div className="setting-row setting-row--stack">
              <div className="setting-row__info">
                <span className="setting-row__label">{t.languageLabel}</span>
                <span className="setting-row__hint">{t.languageHint}</span>
              </div>
              <div className="segmented" role="radiogroup" aria-label={t.languageLabel}>
                {LANGUAGE_CHOICES.map((opt) => (
                  <button
                    key={opt.id}
                    type="button"
                    role="radio"
                    aria-checked={draft.language === opt.id}
                    className={`segmented__btn ${draft.language === opt.id ? "is-active" : ""}`}
                    onClick={() =>
                      commit({ ...draft, language: opt.id, languageSelected: true })
                    }
                  >
                    {opt.label}
                  </button>
                ))}
              </div>
            </div>

            <div className="setting-row setting-row--stack">
              <div className="setting-row__info">
                <span className="setting-row__label">{t.themeLabel}</span>
                <span className="setting-row__hint">{t.themeHint}</span>
              </div>
              <div className="segmented" role="radiogroup" aria-label={t.themeLabel}>
                {(
                  [
                    { id: "light", label: t.themeLight },
                    { id: "dark", label: t.themeDark },
                    { id: "auto", label: t.themeAuto },
                  ] as const
                ).map((opt) => (
                  <button
                    key={opt.id}
                    type="button"
                    role="radio"
                    aria-checked={draft.theme === opt.id}
                    className={`segmented__btn ${draft.theme === opt.id ? "is-active" : ""}`}
                    onClick={() => commit({ ...draft, theme: opt.id })}
                  >
                    {opt.label}
                  </button>
                ))}
              </div>
            </div>

            <div className="setting-row">
              <div className="setting-row__info">
                <span className="setting-row__label">{t.compactModeLabel}</span>
                <span className="setting-row__hint">{t.compactModeHint}</span>
              </div>
              <button
                type="button"
                role="switch"
                aria-checked={draft.compactMode}
                className={`toggle ${draft.compactMode ? "is-on" : ""}`}
                onClick={() =>
                  commit({
                    ...draft,
                    compactMode: !draft.compactMode,
                  })
                }
              >
                <span className="toggle__thumb" />
              </button>
            </div>

            <div className="setting-row">
              <div className="setting-row__info">
                <span className="setting-row__label">{t.showRemainingLabel}</span>
                <span className="setting-row__hint">{t.showRemainingHint}</span>
              </div>
              <button
                type="button"
                role="switch"
                aria-checked={draft.showRemainingQuota}
                className={`toggle ${draft.showRemainingQuota ? "is-on" : ""}`}
                onClick={() =>
                  commit({
                    ...draft,
                    showRemainingQuota: !draft.showRemainingQuota,
                  })
                }
              >
                <span className="toggle__thumb" />
              </button>
            </div>
          </div>
        </div>

        {/* Enabled Providers */}
        <div className="settings-group">
          <h3 className="settings-group__title">{t.sectionProviders}</h3>
          <div className="surface-card settings-card">
            {(
              [
                { key: "chatgpt", label: "ChatGPT Pro", hint: t.providerChatgptHint },
                { key: "claude", label: "Claude Pro", hint: t.providerClaudeHint },
                {
                  key: "gemini",
                  label: "Gemini AI Pro (Antigravity)",
                  hint: t.providerGeminiHint,
                },
                { key: "deepseek", label: "DeepSeek API", hint: t.providerDeepseekHint },
              ] as const
            ).map((item) => {
              const isOn = draft.enabledProviders[item.key];
              return (
                <div className="setting-row" key={item.key}>
                  <div className="setting-row__info">
                    <span className="setting-row__label">{item.label}</span>
                    <span className="setting-row__hint">{item.hint}</span>
                  </div>
                  <button
                    type="button"
                    role="switch"
                    aria-checked={isOn}
                    className={`toggle ${isOn ? "is-on" : ""}`}
                    onClick={() =>
                      commit({
                        ...draft,
                        enabledProviders: {
                          ...draft.enabledProviders,
                          [item.key]: !isOn,
                        },
                      })
                    }
                  >
                    <span className="toggle__thumb" />
                  </button>
                </div>
              );
            })}
          </div>
        </div>

        {/* Mascot Settings */}
        <div className="settings-group" ref={mascotSectionRef} id="mascot-settings-section">
          <h3 className="settings-group__title">{t.sectionMascot}</h3>
          <div className="surface-card settings-card">
            <div className="setting-row">
              <div className="setting-row__info">
                <span className="setting-row__label">{t.mascotEnabledLabel}</span>
                <span className="setting-row__hint">{t.mascotEnabledHint}</span>
              </div>
              <button
                type="button"
                role="switch"
                aria-checked={draft.mascot.mode !== "disabled"}
                className={`toggle ${draft.mascot.mode !== "disabled" ? "is-on" : ""}`}
                onClick={() =>
                  commit({
                    ...draft,
                    mascot: {
                      ...draft.mascot,
                      mode: draft.mascot.mode === "disabled" ? "window" : "disabled",
                    },
                  })
                }
              >
                <span className="toggle__thumb" />
              </button>
            </div>

            {draft.mascot.mode !== "disabled" && (
              <>
                <div className="setting-row setting-row--stack">
                  <div className="setting-row__info">
                    <span className="setting-row__label">{t.mascotModeLabel}</span>
                    <span className="setting-row__hint">{t.mascotModeHint}</span>
                  </div>
                  <div
                    className="segmented segmented--2"
                    role="radiogroup"
                    aria-label={t.mascotModeLabel}
                  >
                    {(
                      [
                        { id: "window", label: t.mascotModeWindow },
                        { id: "desktop", label: t.mascotModeDesktop },
                      ] as const
                    ).map((opt) => (
                      <button
                        key={opt.id}
                        type="button"
                        role="radio"
                        aria-checked={draft.mascot.mode === opt.id}
                        className={`segmented__btn ${draft.mascot.mode === opt.id ? "is-active" : ""}`}
                        onClick={() =>
                          commit({
                            ...draft,
                            mascot: { ...draft.mascot, mode: opt.id },
                          })
                        }
                      >
                        {opt.label}
                      </button>
                    ))}
                  </div>
                </div>
                <div className="setting-row setting-row--stack">
                  <span className="setting-row__label">{t.mascotSpeedLabel}</span>
                  <div className="segmented" role="radiogroup" aria-label={t.mascotSpeedLabel}>
                    {(
                      [
                        { id: "slow", label: t.mascotSpeedSlow },
                        { id: "normal", label: t.mascotSpeedNormal },
                        { id: "fast", label: t.mascotSpeedFast },
                      ] as const
                    ).map((opt) => (
                      <button
                        key={opt.id}
                        type="button"
                        role="radio"
                        aria-checked={draft.mascot.speed === opt.id}
                        className={`segmented__btn ${draft.mascot.speed === opt.id ? "is-active" : ""}`}
                        onClick={() =>
                          commit({
                            ...draft,
                            mascot: { ...draft.mascot, speed: opt.id },
                          })
                        }
                      >
                        {opt.label}
                      </button>
                    ))}
                  </div>
                </div>

                <div className="setting-row setting-row--stack">
                  <span className="setting-row__label">{t.mascotSizeLabel}</span>
                  <div className="segmented" role="radiogroup" aria-label={t.mascotSizeLabel}>
                    {(
                      [
                        { id: "small", label: t.mascotSizeSmall },
                        { id: "medium", label: t.mascotSizeMedium },
                        { id: "large", label: t.mascotSizeLarge },
                      ] as const
                    ).map((opt) => (
                      <button
                        key={opt.id}
                        type="button"
                        role="radio"
                        aria-checked={draft.mascot.size === opt.id}
                        className={`segmented__btn ${draft.mascot.size === opt.id ? "is-active" : ""}`}
                        onClick={() =>
                          commit({
                            ...draft,
                            mascot: { ...draft.mascot, size: opt.id },
                          })
                        }
                      >
                        {opt.label}
                      </button>
                    ))}
                  </div>
                </div>

                <div className="setting-row">
                  <div className="setting-row__info">
                    <span className="setting-row__label">{t.mascotMovementLabel}</span>
                    <span className="setting-row__hint">
                      {draft.mascot.movementPaused
                        ? t.mascotMovementHintPaused
                        : t.mascotMovementHintActive}
                    </span>
                  </div>
                  <button
                    type="button"
                    role="switch"
                    aria-checked={!draft.mascot.movementPaused}
                    className={`toggle ${!draft.mascot.movementPaused ? "is-on" : ""}`}
                    onClick={() =>
                      commit({
                        ...draft,
                        mascot: {
                          ...draft.mascot,
                          movementPaused: !draft.mascot.movementPaused,
                        },
                      })
                    }
                  >
                    <span className="toggle__thumb" />
                  </button>
                </div>

                <div className="setting-row">
                  <div className="setting-row__info">
                    <span className="setting-row__label">{t.mascotCursorLabel}</span>
                    <span className="setting-row__hint">{t.mascotCursorHint}</span>
                  </div>
                  <button
                    type="button"
                    role="switch"
                    aria-checked={draft.mascot.reactToCursor}
                    className={`toggle ${draft.mascot.reactToCursor ? "is-on" : ""}`}
                    onClick={() =>
                      commit({
                        ...draft,
                        mascot: {
                          ...draft.mascot,
                          reactToCursor: !draft.mascot.reactToCursor,
                        },
                      })
                    }
                  >
                    <span className="toggle__thumb" />
                  </button>
                </div>

                <div className="setting-row">
                  <div className="setting-row__info">
                    <span className="setting-row__label">{t.mascotEventsLabel}</span>
                    <span className="setting-row__hint">{t.mascotEventsHint}</span>
                  </div>
                  <button
                    type="button"
                    role="switch"
                    aria-checked={draft.mascot.reactToAppEvents}
                    className={`toggle ${draft.mascot.reactToAppEvents ? "is-on" : ""}`}
                    onClick={() =>
                      commit({
                        ...draft,
                        mascot: {
                          ...draft.mascot,
                          reactToAppEvents: !draft.mascot.reactToAppEvents,
                        },
                      })
                    }
                  >
                    <span className="toggle__thumb" />
                  </button>
                </div>

                <div className="setting-row">
                  <div className="setting-row__info">
                    <span className="setting-row__label">{t.mascotRandomLabel}</span>
                    <span className="setting-row__hint">{t.mascotRandomHint}</span>
                  </div>
                  <button
                    type="button"
                    role="switch"
                    aria-checked={draft.mascot.randomBehaviors}
                    className={`toggle ${draft.mascot.randomBehaviors ? "is-on" : ""}`}
                    onClick={() =>
                      commit({
                        ...draft,
                        mascot: {
                          ...draft.mascot,
                          randomBehaviors: !draft.mascot.randomBehaviors,
                        },
                      })
                    }
                  >
                    <span className="toggle__thumb" />
                  </button>
                </div>
              </>
            )}
          </div>
        </div>

        {/* Monitoring & Windows behavior */}
        <div className="settings-group">
          <h3 className="settings-group__title">{t.sectionMonitoring}</h3>
          <div className="surface-card settings-card">
            <div className="setting-row">
              <div className="setting-row__info">
                <span className="setting-row__label">{t.autoRefreshLabel}</span>
                <span className="setting-row__hint">{t.autoRefreshHint}</span>
              </div>
              <button
                type="button"
                role="switch"
                aria-checked={draft.autoRefresh}
                className={`toggle ${draft.autoRefresh ? "is-on" : ""}`}
                onClick={() => commit({ ...draft, autoRefresh: !draft.autoRefresh })}
              >
                <span className="toggle__thumb" />
              </button>
            </div>

            {draft.autoRefresh && (
              <div className="setting-row">
                <div className="setting-row__info">
                  <span className="setting-row__label">{t.intervalLabel}</span>
                  <span className="setting-row__hint">{t.intervalHint}</span>
                </div>
                <select
                  className="minimal-select tabular-nums"
                  value={draft.refreshIntervalSeconds}
                  onChange={(e) =>
                    commit({ ...draft, refreshIntervalSeconds: Number(e.target.value) })
                  }
                >
                  {INTERVAL_OPTIONS.map((o) => (
                    <option key={o.value} value={o.value}>
                      {o.label}
                    </option>
                  ))}
                </select>
              </div>
            )}

            <div className="setting-row">
              <div className="setting-row__info">
                <span className="setting-row__label">{t.startWithWindowsLabel}</span>
                <span className="setting-row__hint">{t.startWithWindowsHint}</span>
              </div>
              <button
                type="button"
                role="switch"
                aria-checked={draft.startWithWindows}
                className={`toggle ${draft.startWithWindows ? "is-on" : ""}`}
                onClick={() =>
                  commit({ ...draft, startWithWindows: !draft.startWithWindows })
                }
              >
                <span className="toggle__thumb" />
              </button>
            </div>

            <div className="setting-row">
              <div className="setting-row__info">
                <span className="setting-row__label">{t.startMinimizedLabel}</span>
                <span className="setting-row__hint">{t.startMinimizedHint}</span>
              </div>
              <button
                type="button"
                role="switch"
                aria-checked={draft.startMinimizedToTray}
                className={`toggle ${draft.startMinimizedToTray ? "is-on" : ""}`}
                onClick={() =>
                  commit({
                    ...draft,
                    startMinimizedToTray: !draft.startMinimizedToTray,
                  })
                }
              >
                <span className="toggle__thumb" />
              </button>
            </div>

            <div className="setting-row">
              <div className="setting-row__info">
                <span className="setting-row__label">{t.alwaysOnTopLabel}</span>
                <span className="setting-row__hint">{t.alwaysOnTopHint}</span>
              </div>
              <button
                type="button"
                role="switch"
                aria-checked={draft.alwaysOnTop}
                className={`toggle ${draft.alwaysOnTop ? "is-on" : ""}`}
                onClick={() =>
                  commit({
                    ...draft,
                    alwaysOnTop: !draft.alwaysOnTop,
                  })
                }
              >
                <span className="toggle__thumb" />
              </button>
            </div>
          </div>
        </div>

        {/* DeepSeek API Config (shown only when DeepSeek is enabled) */}
        {draft.enabledProviders.deepseek && (
          <div className="settings-group">
            <h3 className="settings-group__title">{t.sectionDeepseek}</h3>
            <div className="surface-card settings-card">
              <div className="setting-row">
                <div className="setting-row__info">
                  <span className="setting-row__label">{t.localProxyLabel}</span>
                  <span className="setting-row__hint">{t.localProxyHint}</span>
                </div>
                <button
                  type="button"
                  role="switch"
                  aria-checked={draft.deepseekProxyEnabled}
                  className={`toggle ${draft.deepseekProxyEnabled ? "is-on" : ""}`}
                  onClick={() =>
                    commit({
                      ...draft,
                      deepseekProxyEnabled: !draft.deepseekProxyEnabled,
                    })
                  }
                >
                  <span className="toggle__thumb" />
                </button>
              </div>

              {draft.deepseekProxyEnabled && (
                <div className="setting-row">
                  <div className="setting-row__info">
                    <span className="setting-row__label">{t.localEndpointLabel}</span>
                    <span className="setting-row__hint">
                      {dashboard.deepseek.proxyRunning
                        ? t.proxyActiveHint
                        : t.proxyStartingHint}
                    </span>
                  </div>
                  <button
                    type="button"
                    className="copy-pill mono-text"
                    onClick={copyProxyUrl}
                  >
                    <span>{dashboard.deepseek.proxyUrl}</span>
                    {copiedProxy ? <Check size={10} /> : <Copy size={10} />}
                  </button>
                </div>
              )}

              <div className="setting-row">
                <div className="setting-row__info">
                  <span className="setting-row__label">{t.includeOpencodeLabel}</span>
                  <span className="setting-row__hint">{t.includeOpencodeHint}</span>
                </div>
                <button
                  type="button"
                  role="switch"
                  aria-checked={draft.deepseekIncludeOpencode}
                  className={`toggle ${draft.deepseekIncludeOpencode ? "is-on" : ""}`}
                  onClick={() =>
                    commit({
                      ...draft,
                      deepseekIncludeOpencode: !draft.deepseekIncludeOpencode,
                    })
                  }
                >
                  <span className="toggle__thumb" />
                </button>
              </div>

              <div className="setting-row setting-row--stack">
                <div className="setting-row__info">
                  <span className="setting-row__label">{t.apiKeyLabel}</span>
                  <span className="setting-row__hint">
                    {dashboard.deepseek.hasApiKey ? t.apiKeyHintSaved : t.apiKeyHintEmpty}
                  </span>
                </div>
                <div className="key-input-row">
                  <input
                    type="password"
                    className="minimal-input"
                    placeholder={
                      dashboard.deepseek.hasApiKey ? t.apiKeyPlaceholderReplace : "sk-..."
                    }
                    value={apiKeyInput}
                    onChange={(e) => setApiKeyInput(e.target.value)}
                  />
                  <button
                    type="button"
                    className="btn-solid"
                    onClick={handleSaveApiKey}
                    disabled={!apiKeyInput.trim()}
                  >
                    <KeyRound size={12} />
                    <span>{t.saveButton}</span>
                  </button>
                  {dashboard.deepseek.hasApiKey && (
                    <button
                      type="button"
                      className="btn-ghost"
                      onClick={handleClearApiKey}
                      title={t.removeKeyTooltip}
                    >
                      <Trash2 size={12} />
                    </button>
                  )}
                </div>
                {apiKeyFeedback && <span className="micro-feedback">{apiKeyFeedback}</span>}
              </div>

              <div className="setting-row">
                <div className="setting-row__info">
                  <span className="setting-row__label">{t.importCsvLabel}</span>
                  <span className="setting-row__hint">{t.importCsvHint}</span>
                </div>
                <div>
                  <input
                    ref={fileInputRef}
                    type="file"
                    accept=".csv,text/csv"
                    multiple
                    style={{ display: "none" }}
                    onChange={(e) => {
                      if (e.target.files && e.target.files.length > 0) {
                        handleCsvFiles(e.target.files);
                      }
                      e.target.value = "";
                    }}
                  />
                  <button
                    type="button"
                    className="btn-ghost"
                    onClick={() => fileInputRef.current?.click()}
                  >
                    <Upload size={12} />
                    <span>CSV</span>
                  </button>
                </div>
              </div>
              {csvFeedback && (
                <div className="setting-row setting-row--tight">
                  <span className="micro-feedback">{csvFeedback}</span>
                </div>
              )}
            </div>
          </div>
        )}

        {/* Provider Diagnostics */}
        <div className="settings-group">
          <div className="settings-group__header">
            <h3 className="settings-group__title">{t.sectionDiagnostics}</h3>
            <button
              type="button"
              className="text-action"
              onClick={() => setShowAdvancedPaths((v) => !v)}
            >
              {showAdvancedPaths ? t.pathsToggleHide : t.pathsToggleShow}
            </button>
          </div>

          <div className="surface-card settings-card">
            {diagnostics.map((d) => {
              const isEnabled =
                d.id === "chatgpt"
                  ? draft.enabledProviders.chatgpt
                  : d.id === "claude"
                    ? draft.enabledProviders.claude
                    : d.id === "gemini"
                      ? draft.enabledProviders.gemini
                      : draft.enabledProviders.deepseek;
              return (
                <div className="diag-row" key={d.id}>
                  <div className="diag-row__top">
                    <span className="diag-row__name">{d.name}</span>
                    <span className="badge-pill badge-pill--subtle">
                      {isEnabled ? statusLabel(d.status, lang) : t.statusHidden}
                    </span>
                  </div>
                  <p className="diag-row__note">{localizedDiagNote(d.id, d.notes)}</p>
                  <div className="diag-row__meta">
                    <span className="mono-text">
                      {d.authDetected ? t.sessionDetected : t.noLocalSession}
                    </span>
                    <span>
                      {isEnabled ? formatLastUpdated(d.lastSync, lang) : t.statusDisabled}
                    </span>
                  </div>
                  {isEnabled && d.lastError && <p className="diag-row__err">{d.lastError}</p>}
                </div>
              );
            })}

            {showAdvancedPaths && (
              <div className="setting-row setting-row--stack">
                <span className="setting-row__label">{t.customPathsTitle}</span>
                <input
                  type="text"
                  className="minimal-input mono-text"
                  placeholder="ChatGPT: ~/.codex/auth.json"
                  value={draft.chatgptAuthPath}
                  onChange={(e) => setDraft({ ...draft, chatgptAuthPath: e.target.value })}
                  onBlur={() => commit(draft)}
                />
                <input
                  type="text"
                  className="minimal-input mono-text"
                  placeholder="Claude: ~/.claude/.credentials.json"
                  value={draft.claudeAuthPath}
                  onChange={(e) => setDraft({ ...draft, claudeAuthPath: e.target.value })}
                  onBlur={() => commit(draft)}
                />
                <input
                  type="text"
                  className="minimal-input mono-text"
                  placeholder="Gemini: ~/.gemini/bin/agy.exe ou oauth_creds.json"
                  value={draft.geminiAuthPath}
                  onChange={(e) => setDraft({ ...draft, geminiAuthPath: e.target.value })}
                  onBlur={() => commit(draft)}
                />
              </div>
            )}
          </div>
        </div>

        <div className="settings-footer-actions">
          <button type="button" className="btn-ghost btn-ghost--full" onClick={onQuit}>
            {t.quitCompletely}
          </button>
        </div>
      </div>
    </div>
  );
}
