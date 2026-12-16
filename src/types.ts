export type ConnectionStatus =
  | "connected"
  | "local_only"
  | "expired"
  | "unconfigured"
  | "unavailable"
  | "error";

export interface QuotaWindow {
  label: string;
  windowKind: "five_hour" | "weekly" | "daily" | "custom" | string;
  usedPercent: number | null;
  remainingPercent: number | null;
  resetsAt: string | null;
  resetAfterSeconds: number | null;
  available: boolean;
  unavailableReason: string | null;
}

export interface BreakdownItem {
  label: string;
  usedPercent: number | null;
  detail: string | null;
}

export interface SubscriptionProviderData {
  id: string;
  name: string;
  planLabel: string | null;
  status: ConnectionStatus;
  statusMessage: string | null;
  sourceDescription: string;
  primaryWindow: QuotaWindow | null;
  weeklyWindow: QuotaWindow | null;
  extraWindows: QuotaWindow[];
  breakdown: BreakdownItem[];
  lastUpdated: string | null;
  stale: boolean;
  rawError: string | null;
}

export interface TokenBreakdown {
  inputTokens: number;
  outputTokens: number;
  cacheReadTokens: number;
  cacheWriteTokens: number;
  totalTokens: number;
  requestCount: number;
}

export interface ModelTokenBreakdown {
  model: string;
  inputTokens: number;
  outputTokens: number;
  cacheTokens: number;
  totalTokens: number;
  requestCount: number;
}

export interface DeepSeekPeriodSummary {
  periodStart: string;
  periodEnd: string;
  totals: TokenBreakdown;
  byModel: ModelTokenBreakdown[];
  costTotal: number | null;
  costCurrency: string | null;
}

export interface DeepSeekBalance {
  isAvailable: boolean;
  currency: string;
  totalBalance: string;
  grantedBalance: string | null;
  toppedUpBalance: string | null;
}

export interface DeepSeekData {
  status: ConnectionStatus;
  statusMessage: string | null;
  currentWeek: DeepSeekPeriodSummary;
  last30Days: DeepSeekPeriodSummary;
  balance: DeepSeekBalance | null;
  hasApiKey: boolean;
  proxyEnabled: boolean;
  proxyRunning: boolean;
  proxyUrl: string;
  includeOpencode: boolean;
  captureNote: string;
  lastUpdated: string | null;
  rawError: string | null;
}

export interface DashboardState {
  chatgpt: SubscriptionProviderData;
  gemini: SubscriptionProviderData;
  claude: SubscriptionProviderData;
  deepseek: DeepSeekData;
  lastGlobalRefresh: string | null;
  isRefreshing: boolean;
}

export type Language = "pt" | "en" | "es";

export interface EnabledProviders {
  chatgpt: boolean;
  claude: boolean;
  gemini: boolean;
  deepseek: boolean;
}

export type MascotMode = "disabled" | "window" | "desktop";
export type MascotSpeed = "slow" | "normal" | "fast";
export type MascotSize = "small" | "medium" | "large";

export interface MascotSettings {
  mode: MascotMode;
  speed: MascotSpeed;
  size: MascotSize;
  movementPaused: boolean;
  reactToCursor: boolean;
  reactToAppEvents: boolean;
  randomBehaviors: boolean;
  desktopX: number | null;
  desktopY: number | null;
}

export interface MonitorWorkArea {
  left: number;
  top: number;
  right: number;
  bottom: number;
  isPrimary: boolean;
}

export interface CursorPoint {
  x: number;
  y: number;
}

export interface AppSettings {
  theme: "light" | "dark" | "auto";
  language: Language;
  languageSelected: boolean;
  compactMode: boolean;
  showRemainingQuota: boolean;
  enabledProviders: EnabledProviders;
  mascot: MascotSettings;
  autoRefresh: boolean;
  refreshIntervalSeconds: number;
  startWithWindows: boolean;
  startMinimizedToTray: boolean;
  alwaysOnTop: boolean;
  deepseekProxyEnabled: boolean;
  deepseekProxyPort: number;
  deepseekIncludeOpencode: boolean;
  chatgptAuthPath: string;
  claudeAuthPath: string;
  geminiAuthPath: string;
}

export interface IntegrationDiagnostic {
  id: string;
  name: string;
  status: ConnectionStatus;
  authSource: string;
  authDetected: boolean;
  endpoint: string;
  notes: string;
  lastSync: string | null;
  lastError: string | null;
}

export interface CsvImportResult {
  kind: string;
  imported: number;
  updated: number;
  skippedDuplicates: number;
  invalidRows: number;
}
