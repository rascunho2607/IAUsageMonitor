import { Check, ChevronDown, Copy, RefreshCw } from "lucide-react";
import { useState } from "react";
import { getTranslations, LOCALE_MAP } from "../i18n";
import type { DeepSeekData, Language } from "../types";
import {
  formatBalance,
  formatExactTokens,
  formatShortDateRange,
  formatTokens,
  statusLabel,
} from "../utils/format";
import { ProviderGlyph } from "./ProviderGlyphs";

interface DeepSeekSectionProps {
  data: DeepSeekData;
  lang: Language;
  onRefresh: () => void;
  onOpenSettings: () => void;
}

export function DeepSeekSection({
  data,
  lang,
  onRefresh,
  onOpenSettings,
}: DeepSeekSectionProps) {
  const [expanded, setExpanded] = useState(false);
  const [activePeriod, setActivePeriod] = useState<"week" | "month">("week");
  const [copiedProxy, setCopiedProxy] = useState(false);

  const t = getTranslations(lang);
  const locale = LOCALE_MAP[lang];

  const selected = activePeriod === "week" ? data.currentWeek : data.last30Days;
  const cacheTotal =
    selected.totals.cacheReadTokens + selected.totals.cacheWriteTokens;

  const hasTrackingSource =
    data.proxyRunning ||
    data.includeOpencode ||
    data.last30Days.totals.requestCount > 0 ||
    data.last30Days.totals.totalTokens > 0 ||
    data.last30Days.costTotal !== null;

  const weekCost =
    data.currentWeek.costTotal !== null
      ? formatBalance(
          data.currentWeek.costCurrency ?? "USD",
          data.currentWeek.costTotal.toFixed(2),
        )
      : null;

  const monthCost =
    data.last30Days.costTotal !== null
      ? formatBalance(
          data.last30Days.costCurrency ?? "USD",
          data.last30Days.costTotal.toFixed(2),
        )
      : null;

  const localizedCaptureNote =
    data.proxyRunning && data.includeOpencode
      ? t.captureNoteProxyAndOpencode(data.proxyUrl)
      : data.proxyRunning
        ? t.captureNoteProxyOnly(data.proxyUrl)
        : data.includeOpencode
          ? t.captureNoteOpencodeOnly
          : t.captureNoteNone;

  const copyProxyUrl = async () => {
    try {
      await navigator.clipboard.writeText(data.proxyUrl);
      setCopiedProxy(true);
      setTimeout(() => setCopiedProxy(false), 1600);
    } catch {
      // ignore clipboard errors
    }
  };

  return (
    <section className="surface-card deepseek-card" aria-label="DeepSeek API">
      <div className="provider-row__header">
        <div className="provider-row__identity">
          <span className="provider-row__glyph">
            <ProviderGlyph id="deepseek" size={14} />
          </span>
          <h2 className="provider-row__name">DeepSeek API</h2>
          {data.balance && (
            <span
              className="badge-pill tabular-nums"
              title={t.officialBalanceTooltip(data.balance.currency)}
            >
              {formatBalance(data.balance.currency, data.balance.totalBalance)}
            </span>
          )}
          {!data.balance && data.proxyRunning && (
            <span className="badge-pill badge-pill--subtle">Proxy</span>
          )}
        </div>

        <div className="provider-row__controls">
          <div
            className="provider-row__status"
            title={data.statusMessage ?? statusLabel(data.status, lang)}
          >
            <span
              className={`status-dot ${
                data.status === "connected"
                  ? "status-dot--solid"
                  : data.status === "local_only"
                    ? "status-dot--ring"
                    : "status-dot--muted"
              }`}
            />
            {data.status !== "connected" && (
              <span className="provider-row__status-text">
                {data.proxyRunning ? t.statusLocalShort : statusLabel(data.status, lang)}
              </span>
            )}
          </div>

          <button
            type="button"
            className="icon-btn icon-btn--xs"
            onClick={onRefresh}
            title={t.refreshProviderTooltip("DeepSeek API")}
            aria-label={t.refreshProviderTooltip("DeepSeek API")}
          >
            <RefreshCw size={11} />
          </button>

          <button
            type="button"
            className={`icon-btn icon-btn--xs chevron-btn ${expanded ? "is-open" : ""}`}
            onClick={() => setExpanded((v) => !v)}
            title={expanded ? t.hideDetails : t.viewModelsAndProxy}
            aria-expanded={expanded}
          >
            <ChevronDown size={12} />
          </button>
        </div>
      </div>

      {/* Period comparison: Current Calendar Week (Sun 00:00) vs Rolling 30 Days */}
      <div className="deepseek-periods">
        <button
          type="button"
          className={`period-tile ${activePeriod === "week" ? "is-active" : ""}`}
          onClick={() => setActivePeriod("week")}
          title={`${formatShortDateRange(data.currentWeek.periodStart, lang)} · ${formatExactTokens(data.currentWeek.totals.totalTokens, lang)}${weekCost ? ` · ${t.costLabel} ${weekCost}` : ""}`}
        >
          <span className="period-tile__label">{t.currentWeek}</span>
          <div className="period-tile__value-row">
            <span className="period-tile__value tabular-nums">
              {hasTrackingSource
                ? formatTokens(data.currentWeek.totals.totalTokens, lang)
                : t.notAvailable}
            </span>
            {hasTrackingSource && <span className="period-tile__unit">{t.tokensUnit}</span>}
          </div>
          <span className="period-tile__meta tabular-nums">
            {hasTrackingSource
              ? `${data.currentWeek.totals.requestCount.toLocaleString(locale)} ${t.reqUnit} · ${weekCost ?? t.sunMidnight}`
              : t.sunMidnightToNow}
          </span>
        </button>

        <button
          type="button"
          className={`period-tile ${activePeriod === "month" ? "is-active" : ""}`}
          onClick={() => setActivePeriod("month")}
          title={`${t.rollingWindowShort} · ${formatExactTokens(data.last30Days.totals.totalTokens, lang)}${monthCost ? ` · ${t.costLabel} ${monthCost}` : ""}`}
        >
          <span className="period-tile__label">{t.last30Days}</span>
          <div className="period-tile__value-row">
            <span className="period-tile__value tabular-nums">
              {hasTrackingSource
                ? formatTokens(data.last30Days.totals.totalTokens, lang)
                : t.notAvailable}
            </span>
            {hasTrackingSource && <span className="period-tile__unit">{t.tokensUnit}</span>}
          </div>
          <span className="period-tile__meta tabular-nums">
            {hasTrackingSource
              ? `${data.last30Days.totals.requestCount.toLocaleString(locale)} ${t.reqUnit} · ${monthCost ?? t.rollingWindow}`
              : t.rollingWindowShort}
          </span>
        </button>
      </div>

      {/* Token composition strip (Input / Output / Cache / Total) */}
      {hasTrackingSource ? (
        <div className="token-strip" aria-label="Token breakdown">
          <div
            className="token-strip__item"
            title={formatExactTokens(selected.totals.inputTokens, lang)}
          >
            <span className="token-strip__label">{t.inputLabel}</span>
            <span className="token-strip__num tabular-nums">
              {formatTokens(selected.totals.inputTokens, lang)}
            </span>
          </div>
          <div
            className="token-strip__item"
            title={formatExactTokens(selected.totals.outputTokens, lang)}
          >
            <span className="token-strip__label">{t.outputLabel}</span>
            <span className="token-strip__num tabular-nums">
              {formatTokens(selected.totals.outputTokens, lang)}
            </span>
          </div>
          <div className="token-strip__item" title={formatExactTokens(cacheTotal, lang)}>
            <span className="token-strip__label">{t.cacheLabel}</span>
            <span className="token-strip__num tabular-nums">
              {formatTokens(cacheTotal, lang)}
            </span>
          </div>
          <div
            className="token-strip__item"
            title={formatExactTokens(selected.totals.totalTokens, lang)}
          >
            <span className="token-strip__label">{t.totalLabel}</span>
            <span className="token-strip__num token-strip__num--strong tabular-nums">
              {formatTokens(selected.totals.totalTokens, lang)}
            </span>
          </div>
        </div>
      ) : (
        <div className="provider-empty">
          <p className="provider-empty__msg">{localizedCaptureNote}</p>
          <button type="button" className="text-action" onClick={onOpenSettings}>
            {t.configureAction}
          </button>
        </div>
      )}

      {/* Expandable per-model breakdown & local proxy copy pill */}
      <div className={`expand-wrap ${expanded ? "is-open" : ""}`}>
        <div className="expand-inner">
          <div className="detail-list">
            {selected.byModel.length > 0 ? (
              selected.byModel.map((m) => (
                <div
                  className="detail-item"
                  key={m.model}
                  title={`${t.inputLabel} ${formatExactTokens(m.inputTokens, lang)} · ${t.outputLabel} ${formatExactTokens(m.outputTokens, lang)} · ${t.cacheLabel} ${formatExactTokens(m.cacheTokens, lang)}`}
                >
                  <span className="detail-item__label mono-text">{m.model}</span>
                  <span className="detail-item__value tabular-nums">
                    {formatTokens(m.totalTokens, lang)}{" "}
                    <span className="detail-item__sub">
                      ({m.requestCount.toLocaleString(locale)})
                    </span>
                  </span>
                </div>
              ))
            ) : (
              <div className="detail-item">
                <span className="detail-item__label">{t.modelsInPeriod}</span>
                <span className="detail-item__value">{t.noCallsCaptured}</span>
              </div>
            )}

            {data.proxyRunning && (
              <div className="detail-item detail-item--proxy">
                <span className="detail-item__label">{t.baseUrlProxy}</span>
                <button
                  type="button"
                  className="copy-pill mono-text"
                  onClick={copyProxyUrl}
                  title={t.copyProxyTooltip}
                >
                  <span>{data.proxyUrl}</span>
                  {copiedProxy ? <Check size={10} /> : <Copy size={10} />}
                </button>
              </div>
            )}

            <p className="detail-footnote">{localizedCaptureNote}</p>
          </div>
        </div>
      </div>
    </section>
  );
}
