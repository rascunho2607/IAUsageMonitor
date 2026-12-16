import { getTranslations, localizeWindowLabel } from "../i18n";
import type {
  DashboardState,
  DeepSeekData,
  EnabledProviders,
  Language,
  QuotaWindow,
  SubscriptionProviderData,
} from "../types";
import {
  formatBalance,
  formatExactTokens,
  formatPercent,
  formatResetLabel,
  formatTokens,
  statusLabel,
} from "../utils/format";
import { ProviderGlyph } from "./ProviderGlyphs";

interface CompactSummaryViewProps {
  dashboard: DashboardState;
  lang: Language;
  enabled: EnabledProviders;
  showRemaining: boolean;
  onOpenSettings: () => void;
}

function shortProviderName(id: string, fallback: string): string {
  switch (id) {
    case "chatgpt":
      return "ChatGPT";
    case "gemini":
      return "Antigravity";
    case "claude":
      return "Claude";
    default:
      return fallback;
  }
}

function shortWindowTag(win: QuotaWindow): string {
  if (win.windowKind === "five_hour") return "5h";
  if (win.windowKind === "weekly") return "7d";
  if (win.windowKind === "daily") return "24h";
  return win.label.replace(/^Janela\s+/i, "");
}

function CompactMetricCell({
  win,
  lang,
  showRemaining,
}: {
  win: QuotaWindow;
  lang: Language;
  showRemaining: boolean;
}) {
  const t = getTranslations(lang);
  const fullLabel = localizeWindowLabel(win.windowKind, win.label, t);

  if (!win.available || win.usedPercent === null) {
    return (
      <div className="compact-metric" title={t.notAvailable}>
        <div className="compact-metric__top">
          <span className="compact-metric__tag">{shortWindowTag(win)}</span>
          <span className="compact-metric__val compact-metric__val--muted">—</span>
        </div>
        <div className="progress-track progress-track--thin">
          <div className="progress-fill progress-fill--empty" style={{ width: "0%" }} />
        </div>
      </div>
    );
  }

  const used = Math.max(0, Math.min(100, win.usedPercent));
  const remaining = win.remainingPercent ?? Math.max(0, 100 - used);
  const val = showRemaining ? remaining : used;
  const isExhausted = used >= 99.5;
  const reset = formatResetLabel(win.resetsAt, win.resetAfterSeconds, lang);
  const tooltip = `${fullLabel}: ${formatPercent(used, lang)} ${t.usedUnit} · ${formatPercent(remaining, lang)} ${t.availableUnit}${reset ? ` · ${reset}` : ""}`;

  return (
    <div className="compact-metric" title={tooltip}>
      <div className="compact-metric__top">
        <span className="compact-metric__tag">{shortWindowTag(win)}</span>
        <span className="compact-metric__val tabular-nums">{formatPercent(val, lang)}</span>
      </div>
      <div className="progress-track progress-track--thin">
        <div
          className={`progress-fill ${!showRemaining && isExhausted ? "progress-fill--full" : ""}`}
          style={{ width: `${val}%` }}
        />
      </div>
    </div>
  );
}

function CompactSubRow({
  data,
  lang,
  showRemaining,
}: {
  data: SubscriptionProviderData;
  lang: Language;
  showRemaining: boolean;
}) {
  const t = getTranslations(lang);
  const windows: QuotaWindow[] = [];
  if (data.primaryWindow) windows.push(data.primaryWindow);
  if (data.weeklyWindow) windows.push(data.weeklyWindow);

  const hasWindows = windows.length > 0;
  const dotClass =
    data.status === "connected" && !data.stale
      ? "status-dot--solid"
      : data.stale || data.status === "local_only"
        ? "status-dot--ring"
        : "status-dot--muted";

  return (
    <div
      className="compact-row"
      title={data.statusMessage ?? `${data.name} · ${statusLabel(data.status, lang)}`}
    >
      <div className="compact-row__head">
        <div className="compact-row__id">
          <span className="compact-row__glyph">
            <ProviderGlyph id={data.id} size={10} />
          </span>
          <span className="compact-row__name">{shortProviderName(data.id, data.name)}</span>
          {data.stale && <span className="compact-tag">{t.cacheBadge}</span>}
        </div>
        <span className={`status-dot ${dotClass}`} />
      </div>

      {hasWindows ? (
        <div className={`compact-metrics ${windows.length === 1 ? "compact-metrics--1" : ""}`}>
          {windows.map((w, idx) => (
            <CompactMetricCell
              key={`${w.windowKind}-${idx}`}
              win={w}
              lang={lang}
              showRemaining={showRemaining}
            />
          ))}
        </div>
      ) : (
        <div className="compact-row__offline">{statusLabel(data.status, lang)}</div>
      )}
    </div>
  );
}

function CompactDeepSeekCard({ data, lang }: { data: DeepSeekData; lang: Language }) {
  const t = getTranslations(lang);
  const hasTracking =
    data.proxyRunning ||
    data.includeOpencode ||
    data.last30Days.totals.requestCount > 0 ||
    data.last30Days.totals.totalTokens > 0;

  const weekCost =
    data.currentWeek.costTotal !== null
      ? ` (${formatBalance(data.currentWeek.costCurrency ?? "USD", data.currentWeek.costTotal.toFixed(2))})`
      : "";
  const monthCost =
    data.last30Days.costTotal !== null
      ? ` (${formatBalance(data.last30Days.costCurrency ?? "USD", data.last30Days.costTotal.toFixed(2))})`
      : "";

  return (
    <div
      className="surface-card compact-deepseek"
      title={`${t.currentWeek}: ${formatExactTokens(data.currentWeek.totals.totalTokens, lang)}${weekCost} | ${t.last30Days}: ${formatExactTokens(data.last30Days.totals.totalTokens, lang)}${monthCost}`}
    >
      <div className="compact-row__head">
        <div className="compact-row__id">
          <span className="compact-row__glyph">
            <ProviderGlyph id="deepseek" size={10} />
          </span>
          <span className="compact-row__name">DeepSeek</span>
          {data.balance && (
            <span className="compact-tag tabular-nums">
              {formatBalance(data.balance.currency, data.balance.totalBalance)}
            </span>
          )}
        </div>
        <span
          className={`status-dot ${
            data.status === "connected"
              ? "status-dot--solid"
              : data.status === "local_only"
                ? "status-dot--ring"
                : "status-dot--muted"
          }`}
        />
      </div>

      <div className="compact-ds-grid">
        <div className="compact-ds-cell">
          <span className="compact-metric__tag">{t.weekShort}</span>
          <span className="compact-metric__val tabular-nums">
            {hasTracking ? formatTokens(data.currentWeek.totals.totalTokens, lang) : "—"}
          </span>
        </div>
        <div className="compact-ds-cell">
          <span className="compact-metric__tag">{t.monthShort}</span>
          <span className="compact-metric__val tabular-nums">
            {hasTracking ? formatTokens(data.last30Days.totals.totalTokens, lang) : "—"}
          </span>
        </div>
      </div>
    </div>
  );
}

export function CompactSummaryView({
  dashboard,
  lang,
  enabled,
  showRemaining,
  onOpenSettings,
}: CompactSummaryViewProps) {
  const t = getTranslations(lang);
  const subs: SubscriptionProviderData[] = [];
  if (enabled.chatgpt) subs.push(dashboard.chatgpt);
  if (enabled.gemini) subs.push(dashboard.gemini);
  if (enabled.claude) subs.push(dashboard.claude);

  if (subs.length === 0 && !enabled.deepseek) {
    return (
      <div className="surface-card empty-providers">
        <p className="empty-providers__text">{t.noActiveProvidersCompact}</p>
        <button type="button" className="text-action" onClick={onOpenSettings}>
          {t.activateAction}
        </button>
      </div>
    );
  }

  return (
    <>
      {subs.length > 0 && (
        <div className="surface-card subscriptions-group">
          {subs.map((p) => (
            <CompactSubRow key={p.id} data={p} lang={lang} showRemaining={showRemaining} />
          ))}
        </div>
      )}
      {enabled.deepseek && <CompactDeepSeekCard data={dashboard.deepseek} lang={lang} />}
    </>
  );
}
