import { ChevronDown, RefreshCw } from "lucide-react";
import { useState } from "react";
import { getTranslations, localizeWindowLabel } from "../i18n";
import type { Language, QuotaWindow, SubscriptionProviderData } from "../types";
import { formatPercent, formatResetLabel, statusLabel } from "../utils/format";
import { ProviderGlyph } from "./ProviderGlyphs";

interface SubscriptionRowProps {
  data: SubscriptionProviderData;
  lang: Language;
  showRemaining: boolean;
  isGlobalRefreshing: boolean;
  onRefreshProvider: (id: string) => void;
  onOpenSettings: () => void;
}

function StatusDot({
  status,
  stale,
  lang,
}: {
  status: SubscriptionProviderData["status"];
  stale: boolean;
  lang: Language;
}) {
  const t = getTranslations(lang);
  if (status === "connected" && !stale) {
    return <span className="status-dot status-dot--solid" title={t.status.connected} />;
  }
  if (status === "local_only" || stale) {
    return (
      <span
        className="status-dot status-dot--ring"
        title={stale ? t.showingCachedTooltip : t.statusLocalShort}
      />
    );
  }
  return <span className="status-dot status-dot--muted" title={statusLabel(status, lang)} />;
}

function WindowMetricBlock({
  windowData,
  lang,
  showRemaining,
}: {
  windowData: QuotaWindow;
  lang: Language;
  showRemaining: boolean;
}) {
  const t = getTranslations(lang);
  const label = localizeWindowLabel(windowData.windowKind, windowData.label, t);

  if (!windowData.available || windowData.usedPercent === null) {
    return (
      <div className="metric-slot metric-slot--unavailable">
        <div className="metric-slot__top">
          <span className="metric-slot__label">{label}</span>
        </div>
        <div className="metric-slot__unavailable-text">{t.notAvailable}</div>
        <div className="progress-track">
          <div className="progress-fill progress-fill--empty" style={{ width: "0%" }} />
        </div>
        <div className="metric-slot__foot">
          <span className="metric-slot__reset">
            {lang === "pt" && windowData.unavailableReason
              ? windowData.unavailableReason
              : t.metricNotProvided}
          </span>
        </div>
      </div>
    );
  }

  const used = Math.max(0, Math.min(100, windowData.usedPercent));
  const remaining = windowData.remainingPercent ?? Math.max(0, 100 - used);
  const resetText = formatResetLabel(windowData.resetsAt, windowData.resetAfterSeconds, lang);
  const isExhausted = used >= 99.5;

  const primaryPercent = showRemaining ? remaining : used;
  const secondaryText = showRemaining
    ? t.usedShort(formatPercent(used, lang))
    : t.remainingShort(formatPercent(remaining, lang));
  const unitText = showRemaining
    ? isExhausted
      ? t.exhaustedUnit
      : t.availableUnit
    : isExhausted
      ? t.limitReachedUnit
      : t.usedUnit;
  const barWidth = showRemaining ? remaining : used;

  return (
    <div className="metric-slot">
      <div className="metric-slot__top">
        <span className="metric-slot__label">{label}</span>
        <span className="metric-slot__remaining tabular-nums">{secondaryText}</span>
      </div>

      <div className="metric-slot__value-row">
        <span className="metric-slot__hero tabular-nums">
          {formatPercent(primaryPercent, lang)}
        </span>
        <span className="metric-slot__unit">{unitText}</span>
      </div>

      <div
        className="progress-track"
        role="progressbar"
        aria-valuenow={Math.round(primaryPercent)}
        aria-valuemin={0}
        aria-valuemax={100}
        aria-label={`${label}: ${formatPercent(primaryPercent, lang)} ${unitText}`}
      >
        <div
          className={`progress-fill ${!showRemaining && isExhausted ? "progress-fill--full" : ""}`}
          style={{ width: `${barWidth}%` }}
        />
      </div>

      <div className="metric-slot__foot">
        <span className="metric-slot__reset tabular-nums">
          {resetText ?? t.resetUnknown}
        </span>
      </div>
    </div>
  );
}

export function SubscriptionRow({
  data,
  lang,
  showRemaining,
  isGlobalRefreshing,
  onRefreshProvider,
  onOpenSettings,
}: SubscriptionRowProps) {
  const [expanded, setExpanded] = useState(false);
  const t = getTranslations(lang);

  const windows: QuotaWindow[] = [];
  if (data.primaryWindow) windows.push(data.primaryWindow);
  if (data.weeklyWindow) windows.push(data.weeklyWindow);
  for (const w of data.extraWindows) windows.push(w);

  const hasWindows = windows.length > 0;
  const hasDetails = data.breakdown.length > 0 || Boolean(data.rawError);
  const isInitialLoading = isGlobalRefreshing && !data.lastUpdated && !hasWindows;

  return (
    <section className="provider-row" aria-label={data.name}>
      <div className="provider-row__header">
        <div className="provider-row__identity">
          <span className="provider-row__glyph">
            <ProviderGlyph id={data.id} size={14} />
          </span>
          <h2 className="provider-row__name">{data.name}</h2>
          {data.planLabel && <span className="badge-pill">{data.planLabel}</span>}
          {data.stale && <span className="badge-pill badge-pill--subtle">{t.cacheBadge}</span>}
        </div>

        <div className="provider-row__controls">
          <div
            className="provider-row__status"
            title={data.statusMessage ?? statusLabel(data.status, lang)}
          >
            <StatusDot status={data.status} stale={data.stale} lang={lang} />
            {data.status !== "connected" && (
              <span className="provider-row__status-text">
                {statusLabel(data.status, lang)}
              </span>
            )}
          </div>

          <button
            type="button"
            className="icon-btn icon-btn--xs"
            onClick={() => onRefreshProvider(data.id)}
            title={t.refreshProviderTooltip(data.name)}
            aria-label={t.refreshProviderTooltip(data.name)}
          >
            <RefreshCw size={11} />
          </button>

          {hasDetails && (
            <button
              type="button"
              className={`icon-btn icon-btn--xs chevron-btn ${expanded ? "is-open" : ""}`}
              onClick={() => setExpanded((v) => !v)}
              title={expanded ? t.hideDetails : t.showDetails}
              aria-expanded={expanded}
            >
              <ChevronDown size={12} />
            </button>
          )}
        </div>
      </div>

      {isInitialLoading ? (
        <div className="metrics-grid metrics-grid--2">
          <div className="skeleton-metric">
            <div className="skeleton-line skeleton-line--sm" />
            <div className="skeleton-line skeleton-line--lg" />
            <div className="skeleton-line skeleton-line--bar" />
          </div>
          <div className="skeleton-metric">
            <div className="skeleton-line skeleton-line--sm" />
            <div className="skeleton-line skeleton-line--lg" />
            <div className="skeleton-line skeleton-line--bar" />
          </div>
        </div>
      ) : hasWindows ? (
        <div
          className={`metrics-grid ${windows.length === 1 ? "metrics-grid--1" : "metrics-grid--2"}`}
        >
          {windows.map((win, idx) => (
            <WindowMetricBlock
              key={`${win.windowKind}-${idx}`}
              windowData={win}
              lang={lang}
              showRemaining={showRemaining}
            />
          ))}
        </div>
      ) : (
        <div className="provider-empty">
          <p className="provider-empty__msg">
            {lang === "pt" && data.statusMessage
              ? data.statusMessage
              : t.unavailableFallbackMsg}
          </p>
          {(data.status === "unconfigured" || data.status === "expired") && (
            <button type="button" className="text-action" onClick={onOpenSettings}>
              {t.configureAction}
            </button>
          )}
        </div>
      )}

      {data.stale && data.statusMessage && (
        <div className="inline-note">{data.statusMessage}</div>
      )}

      {hasDetails && (
        <div className={`expand-wrap ${expanded ? "is-open" : ""}`}>
          <div className="expand-inner">
            <div className="detail-list">
              {data.breakdown.map((item, i) => {
                const displayPct =
                  item.usedPercent !== null
                    ? showRemaining && data.id === "gemini"
                      ? Math.max(0, 100 - item.usedPercent)
                      : item.usedPercent
                    : null;
                return (
                  <div className="detail-item" key={`${item.label}-${i}`}>
                    <span className="detail-item__label">{item.label}</span>
                    <span className="detail-item__value tabular-nums">
                      {displayPct !== null
                        ? `${formatPercent(displayPct, lang)}${showRemaining && data.id === "gemini" ? t.availableShortSuffix : ""}`
                        : item.detail ?? "—"}
                    </span>
                  </div>
                );
              })}
              {data.rawError && (
                <div className="detail-item detail-item--error">
                  <span className="detail-item__label">{t.diagnosticLabel}</span>
                  <span className="detail-item__value">{data.rawError}</span>
                </div>
              )}
            </div>
          </div>
        </div>
      )}
    </section>
  );
}
