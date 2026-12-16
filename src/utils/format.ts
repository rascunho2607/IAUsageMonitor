import { getTranslations, LOCALE_MAP } from "../i18n";
import type { ConnectionStatus, Language } from "../types";

function decSep(lang: Language): string {
  return lang === "en" ? "." : ",";
}

export function formatTokens(count: number, lang: Language = "pt"): string {
  if (!Number.isFinite(count) || count < 0) return "—";
  const sep = decSep(lang);
  if (count >= 1_000_000_000) {
    return `${(count / 1_000_000_000).toFixed(2).replace(".", sep)}B`;
  }
  if (count >= 1_000_000) {
    const val = count / 1_000_000;
    return `${val >= 100 ? val.toFixed(0) : val >= 10 ? val.toFixed(1) : val.toFixed(2)}M`.replace(
      ".",
      sep,
    );
  }
  if (count >= 1_000) {
    const val = count / 1_000;
    return `${val >= 100 ? val.toFixed(0) : val.toFixed(1)}K`.replace(".", sep);
  }
  return count.toLocaleString(LOCALE_MAP[lang]);
}

export function formatExactTokens(count: number, lang: Language = "pt"): string {
  const t = getTranslations(lang);
  return `${Math.max(0, Math.round(count)).toLocaleString(LOCALE_MAP[lang])} ${t.tokensUnit}`;
}

export function formatPercent(value: number | null, lang: Language = "pt"): string {
  if (value === null || !Number.isFinite(value)) return "—";
  const rounded = Math.round(value * 10) / 10;
  return Number.isInteger(rounded)
    ? `${rounded}%`
    : `${rounded.toFixed(1).replace(".", decSep(lang))}%`;
}

export function formatResetLabel(
  resetsAt: string | null,
  resetAfterSeconds: number | null,
  lang: Language = "pt",
): string | null {
  const t = getTranslations(lang);
  const locale = LOCALE_MAP[lang];

  let target: Date | null = null;
  if (resetsAt) {
    const parsed = new Date(resetsAt);
    if (!Number.isNaN(parsed.getTime())) {
      target = parsed;
    }
  } else if (resetAfterSeconds !== null && resetAfterSeconds > 0) {
    target = new Date(Date.now() + resetAfterSeconds * 1000);
  }

  if (!target) return null;

  const diffMs = target.getTime() - Date.now();
  if (diffMs <= 0) return t.resettingSoon;

  const totalMins = Math.round(diffMs / 60_000);
  const days = Math.floor(totalMins / (60 * 24));
  const hours = Math.floor((totalMins % (60 * 24)) / 60);
  const mins = totalMins % 60;

  const timeStr = target.toLocaleTimeString(locale, {
    hour: "2-digit",
    minute: "2-digit",
    hour12: false,
  });

  if (days >= 1) {
    const weekday = target
      .toLocaleDateString(locale, { weekday: "short" })
      .replace(/\.$/, "");
    return t.resetsOn(weekday, timeStr);
  }

  if (hours >= 1) {
    return mins > 0
      ? t.resetsInHoursMins(hours, mins, timeStr)
      : t.resetsInHours(hours, timeStr);
  }

  return t.resetsInMins(Math.max(1, mins), timeStr);
}

export function formatLastUpdated(iso: string | null, lang: Language = "pt"): string {
  const t = getTranslations(lang);
  const locale = LOCALE_MAP[lang];
  if (!iso) return t.neverUpdated;
  const d = new Date(iso);
  if (Number.isNaN(d.getTime())) return "—";

  const diffSec = Math.max(0, Math.floor((Date.now() - d.getTime()) / 1000));
  if (diffSec < 15) return t.updatedNow;
  if (diffSec < 60) return t.secondsAgo(diffSec);

  const mins = Math.floor(diffSec / 60);
  if (mins < 60) return t.minutesAgo(mins);

  const time = d.toLocaleTimeString(locale, {
    hour: "2-digit",
    minute: "2-digit",
    hour12: false,
  });
  return t.atTime(time);
}

export function formatShortDateRange(startIso: string, lang: Language = "pt"): string {
  const t = getTranslations(lang);
  const start = new Date(startIso);
  if (Number.isNaN(start.getTime())) return "";
  const day = start.toLocaleDateString(LOCALE_MAP[lang], {
    day: "2-digit",
    month: "2-digit",
  });
  return t.sunRangePrefix(day);
}

export function statusLabel(status: ConnectionStatus, lang: Language = "pt"): string {
  return getTranslations(lang).status[status];
}

export function formatBalance(currency: string, amount: string): string {
  const num = Number.parseFloat(amount);
  if (!Number.isFinite(num)) return `${currency} ${amount}`;
  const symbol = currency === "USD" ? "$" : currency === "CNY" ? "¥" : `${currency} `;
  return `${symbol}${num.toFixed(2)}`;
}
