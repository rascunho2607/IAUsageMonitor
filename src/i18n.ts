import type { ConnectionStatus, Language } from "./types";

export const LOCALE_MAP: Record<Language, string> = {
  pt: "pt-BR",
  en: "en-US",
  es: "es-ES",
};

export interface Translations {
  // Header & Footer
  refreshTooltip: string;
  compactExpandTooltip: string;
  compactCollapseTooltip: string;
  themeLightTooltip: string;
  themeDarkTooltip: string;
  themeAutoTooltip: string;
  settingsTooltip: string;
  hideTooltip: string;
  activeCount: (active: number, total: number) => string;
  updating: string;
  neverUpdated: string;
  updatedNow: string;
  secondsAgo: (s: number) => string;
  minutesAgo: (m: number) => string;
  atTime: (time: string) => string;

  // Empty states
  noActiveProviders: string;
  noActiveProvidersCompact: string;
  configureProviders: string;
  activateAction: string;

  // Quota & Subscription cards
  window5h: string;
  windowWeekly: string;
  window24h: string;
  usedUnit: string;
  availableUnit: string;
  limitReachedUnit: string;
  exhaustedUnit: string;
  remainingShort: (pct: string) => string;
  usedShort: (pct: string) => string;
  availableShortSuffix: string;
  notAvailable: string;
  metricNotProvided: string;
  resetUnknown: string;
  resettingSoon: string;
  resetsOn: (weekday: string, time: string) => string;
  resetsInHoursMins: (h: number, m: number, time: string) => string;
  resetsInHours: (h: number, time: string) => string;
  resetsInMins: (m: number, time: string) => string;
  cacheBadge: string;
  showingCachedTooltip: string;
  refreshProviderTooltip: (name: string) => string;
  showDetails: string;
  hideDetails: string;
  unavailableFallbackMsg: string;
  configureAction: string;
  diagnosticLabel: string;

  // Connection statuses
  status: Record<ConnectionStatus, string>;
  statusLocalShort: string;
  statusHidden: string;
  statusDisabled: string;

  // DeepSeek section
  currentWeek: string;
  last30Days: string;
  weekShort: string;
  monthShort: string;
  tokensUnit: string;
  reqUnit: string;
  sunMidnight: string;
  sunMidnightToNow: string;
  sunRangePrefix: (day: string) => string;
  rollingWindow: string;
  rollingWindowShort: string;
  inputLabel: string;
  outputLabel: string;
  cacheLabel: string;
  totalLabel: string;
  costLabel: string;
  modelsInPeriod: string;
  noCallsCaptured: string;
  baseUrlProxy: string;
  copyProxyTooltip: string;
  viewModelsAndProxy: string;
  officialBalanceTooltip: (currency: string) => string;
  captureNoteProxyAndOpencode: (url: string) => string;
  captureNoteProxyOnly: (url: string) => string;
  captureNoteOpencodeOnly: string;
  captureNoteNone: string;

  // Settings View
  backToPanel: string;
  saving: string;
  sectionAppearance: string;
  languageLabel: string;
  languageHint: string;
  themeLabel: string;
  themeHint: string;
  themeLight: string;
  themeDark: string;
  themeAuto: string;
  compactModeLabel: string;
  compactModeHint: string;
  showRemainingLabel: string;
  showRemainingHint: string;

  sectionProviders: string;
  providerChatgptHint: string;
  providerClaudeHint: string;
  providerGeminiHint: string;
  providerDeepseekHint: string;

  sectionMascot: string;
  mascotEnabledLabel: string;
  mascotEnabledHint: string;
  mascotModeLabel: string;
  mascotModeHint: string;
  mascotModeDisabled: string;
  mascotModeWindow: string;
  mascotModeDesktop: string;
  mascotSpeedLabel: string;
  mascotSpeedSlow: string;
  mascotSpeedNormal: string;
  mascotSpeedFast: string;
  mascotSizeLabel: string;
  mascotSizeSmall: string;
  mascotSizeMedium: string;
  mascotSizeLarge: string;
  mascotMovementLabel: string;
  mascotMovementHintActive: string;
  mascotMovementHintPaused: string;
  mascotCursorLabel: string;
  mascotCursorHint: string;
  mascotEventsLabel: string;
  mascotEventsHint: string;
  mascotRandomLabel: string;
  mascotRandomHint: string;

  sectionMonitoring: string;
  autoRefreshLabel: string;
  autoRefreshHint: string;
  intervalLabel: string;
  intervalHint: string;
  startWithWindowsLabel: string;
  startWithWindowsHint: string;
  startMinimizedLabel: string;
  startMinimizedHint: string;
  alwaysOnTopLabel: string;
  alwaysOnTopHint: string;

  sectionDeepseek: string;
  localProxyLabel: string;
  localProxyHint: string;
  localEndpointLabel: string;
  proxyActiveHint: string;
  proxyStartingHint: string;
  includeOpencodeLabel: string;
  includeOpencodeHint: string;
  apiKeyLabel: string;
  apiKeyHintSaved: string;
  apiKeyHintEmpty: string;
  apiKeyPlaceholderReplace: string;
  saveButton: string;
  removeKeyTooltip: string;
  apiKeySaving: string;
  apiKeySaved: string;
  apiKeyRemoved: string;
  importCsvLabel: string;
  importCsvHint: string;
  importingCsv: string;
  csvKindAmount: string;
  csvKindCost: string;
  csvKindGeneric: string;
  csvNewCount: (n: number) => string;
  csvUpdatedCount: (n: number) => string;
  csvSameCount: (n: number) => string;
  csvZeroRecords: string;

  sectionDiagnostics: string;
  pathsToggleShow: string;
  pathsToggleHide: string;
  sessionDetected: string;
  noLocalSession: string;
  customPathsTitle: string;
  quitCompletely: string;

  // Localized provider notes in diagnostics
  diagNotes: {
    chatgpt: string;
    claude: string;
    gemini: string;
    deepseek: string;
  };
}

const pt: Translations = {
  refreshTooltip: "Atualizar dados (Ctrl+R)",
  compactExpandTooltip: "Expandir para modo normal (Ctrl+M)",
  compactCollapseTooltip: "Modo resumido compacto (Ctrl+M)",
  themeLightTooltip: "Tema: Claro (clique para alternar)",
  themeDarkTooltip: "Tema: Escuro (clique para alternar)",
  themeAutoTooltip: "Tema: Automático (Windows)",
  settingsTooltip: "Configurações (Ctrl+,)",
  hideTooltip: "Ocultar na bandeja (Esc)",
  activeCount: (a, t) => `${a}/${t} ativos`,
  updating: "Atualizando...",
  neverUpdated: "Nunca atualizado",
  updatedNow: "Atualizado agora",
  secondsAgo: (s) => `Há ${s}s`,
  minutesAgo: (m) => `Há ${m} min`,
  atTime: (time) => `Às ${time}`,

  noActiveProviders: "Nenhum provedor está habilitado no painel.",
  noActiveProvidersCompact: "Nenhum provedor ativo.",
  configureProviders: "Configurar provedores",
  activateAction: "Ativar",

  window5h: "Janela 5h",
  windowWeekly: "Limite semanal",
  window24h: "Janela 24h",
  usedUnit: "utilizado",
  availableUnit: "disponível",
  limitReachedUnit: "limite atingido",
  exhaustedUnit: "esgotado",
  remainingShort: (pct) => `${pct} rest.`,
  usedShort: (pct) => `${pct} usado`,
  availableShortSuffix: " disp.",
  notAvailable: "Não disponível",
  metricNotProvided: "Métrica não fornecida",
  resetUnknown: "Reinício não informado",
  resettingSoon: "Reiniciando em breve",
  resetsOn: (weekday, time) => `Reinicia ${weekday}. ${time}`,
  resetsInHoursMins: (h, m, time) => `Reinicia em ${h}h ${m}m · ${time}`,
  resetsInHours: (h, time) => `Reinicia em ${h}h · ${time}`,
  resetsInMins: (m, time) => `Reinicia em ${m}m · ${time}`,
  cacheBadge: "Cache",
  showingCachedTooltip: "Exibindo último dado salvo",
  refreshProviderTooltip: (name) => `Atualizar ${name}`,
  showDetails: "Ver detalhes",
  hideDetails: "Ocultar detalhes",
  unavailableFallbackMsg: "Dados de consumo indisponíveis no momento.",
  configureAction: "Configurar",
  diagnosticLabel: "Diagnóstico",

  status: {
    connected: "Conectado",
    local_only: "Captura local",
    expired: "Sessão expirada",
    unconfigured: "Não configurado",
    unavailable: "Indisponível",
    error: "Erro",
  },
  statusLocalShort: "Local",
  statusHidden: "Oculto",
  statusDisabled: "Desativado",

  currentWeek: "Semana atual",
  last30Days: "Últimos 30 dias",
  weekShort: "Sem",
  monthShort: "30d",
  tokensUnit: "tokens",
  reqUnit: "req",
  sunMidnight: "Dom 00:00",
  sunMidnightToNow: "Dom 00:00 → agora",
  sunRangePrefix: (day) => `Dom ${day} 00:00 → agora`,
  rollingWindow: "Janela móvel",
  rollingWindowShort: "Janela móvel 30d",
  inputLabel: "Entrada",
  outputLabel: "Saída",
  cacheLabel: "Cache",
  totalLabel: "Total",
  costLabel: "Custo",
  modelsInPeriod: "Modelos no período",
  noCallsCaptured: "Nenhuma chamada capturada",
  baseUrlProxy: "Base URL (Proxy)",
  copyProxyTooltip: "Copiar URL do proxy local DeepSeek",
  viewModelsAndProxy: "Ver modelos e proxy",
  officialBalanceTooltip: (cur) => `Saldo oficial (${cur})`,
  captureNoteProxyAndOpencode: (url) =>
    `Captura local ativa (proxy ${url} + OpenCode + CSVs). Contabiliza apenas chamadas capturadas localmente ou importadas.`,
  captureNoteProxyOnly: (url) =>
    `Proxy local ativo em ${url}. Contabiliza chamadas roteadas pelo proxy e CSVs oficiais importados (amount/cost).`,
  captureNoteOpencodeOnly:
    "Contabiliza CSVs importados e sessões locais do OpenCode (API DeepSeek não expõe histórico retroativo).",
  captureNoteNone:
    "A API DeepSeek não expõe histórico retroativo de tokens. Ative o proxy local ou importe os CSVs oficiais (amount/cost).",

  backToPanel: "Voltar ao painel",
  saving: "Salvando...",
  sectionAppearance: "Aparência",
  languageLabel: "Idioma",
  languageHint: "Português (padrão), English ou Español",
  themeLabel: "Tema da interface",
  themeHint: "Automático acompanha a preferência do Windows",
  themeLight: "Claro",
  themeDark: "Escuro",
  themeAuto: "Automático",
  compactModeLabel: "Modo resumido",
  compactModeHint: "Janela microcompacta (~80% menor) com resumo essencial",
  showRemainingLabel: "Exibir limite disponível",
  showRemainingHint: "Destaca o percentual restante dos limites em vez do consumido",

  sectionProviders: "Provedores exibidos",
  providerChatgptHint: "Sessão local Codex CLI (~/.codex/auth.json)",
  providerClaudeHint: "Sessão local Claude Code (~/.claude/.credentials.json)",
  providerGeminiHint: "Antigravity CLI (agy usage) ou Gemini CLI",
  providerDeepseekHint: "Proxy local de tokens, CSV e saldo oficial",

  sectionMascot: "Mascote",
  mascotEnabledLabel: "Ativar mascote",
  mascotEnabledHint: "Exibe o fantasminha animado no app ou na área de trabalho",
  mascotModeLabel: "Modo de exibição",
  mascotModeHint: "Dentro da janela ou livre sobre a área de trabalho",
  mascotModeDisabled: "Desativado",
  mascotModeWindow: "Na janela",
  mascotModeDesktop: "Área de trabalho",
  mascotSpeedLabel: "Velocidade",
  mascotSpeedSlow: "Lenta",
  mascotSpeedNormal: "Normal",
  mascotSpeedFast: "Rápida",
  mascotSizeLabel: "Tamanho",
  mascotSizeSmall: "Pequeno",
  mascotSizeMedium: "Médio",
  mascotSizeLarge: "Grande",
  mascotMovementLabel: "Movimentação",
  mascotMovementHintActive: "Ativada · passeia de forma autônoma",
  mascotMovementHintPaused: "Pausada · permanece no lugar atual",
  mascotCursorLabel: "Reações ao cursor",
  mascotCursorHint: "Acompanha o cursor com os olhos e demonstra curiosidade",
  mascotEventsLabel: "Reações aos eventos do aplicativo",
  mascotEventsHint: "Reage discretamente a atualizações e falhas de conexão",
  mascotRandomLabel: "Comportamentos aleatórios",
  mascotRandomHint: "Pulos, giros, espiadas e pequenas expressões espontâneas",

  sectionMonitoring: "Monitoramento e Windows",
  autoRefreshLabel: "Atualização automática",
  autoRefreshHint: "Consulta em segundo plano sem travar a UI",
  intervalLabel: "Intervalo",
  intervalHint: "Recomendado 5 min para evitar 429",
  startWithWindowsLabel: "Iniciar com o Windows",
  startWithWindowsHint: "Registro do usuário atual (HKCU)",
  startMinimizedLabel: "Iniciar minimizado na bandeja",
  startMinimizedHint: "Mantém o ícone ativo sem abrir o popup",
  alwaysOnTopLabel: "Sempre visível",
  alwaysOnTopHint: "Mantém a janela sobreposta acima de outros aplicativos",

  sectionDeepseek: "DeepSeek API",
  localProxyLabel: "Proxy local de captura",
  localProxyHint: "Aponte o base_url para registrar tokens reais automaticamente",
  localEndpointLabel: "Endpoint local",
  proxyActiveHint: "Ativo · encaminha para api.deepseek.com",
  proxyStartingHint: "Iniciando...",
  includeOpencodeLabel: "Incluir sessões do OpenCode",
  includeOpencodeHint: "Lê modelos DeepSeek no banco local do OpenCode (somente leitura)",
  apiKeyLabel: "Chave da API (opcional · consulta saldo oficial)",
  apiKeyHintSaved: "Criptografada localmente via Windows DPAPI. Chave configurada.",
  apiKeyHintEmpty: "Criptografada localmente via Windows DPAPI. Nenhuma chave salva.",
  apiKeyPlaceholderReplace: "Substituir chave salva (sk-...)",
  saveButton: "Salvar",
  removeKeyTooltip: "Remover chave salva",
  apiKeySaving: "Salvando com Windows DPAPI...",
  apiKeySaved: "Chave criptografada e salva.",
  apiKeyRemoved: "Chave removida.",
  importCsvLabel: "Importar histórico CSV",
  importCsvHint: "Aceita amount-*.csv e cost-*.csv do DeepSeek (pode selecionar ambos)",
  importingCsv: "Importando CSV...",
  csvKindAmount: "Tokens",
  csvKindCost: "Custo",
  csvKindGeneric: "CSV",
  csvNewCount: (n) => `${n} novos`,
  csvUpdatedCount: (n) => `${n} atualizados`,
  csvSameCount: (n) => `${n} iguais`,
  csvZeroRecords: "0 registros",

  sectionDiagnostics: "Estado das integrações",
  pathsToggleShow: "Caminhos",
  pathsToggleHide: "Ocultar caminhos",
  sessionDetected: "Sessão detectada",
  noLocalSession: "Sem sessão local",
  customPathsTitle: "Caminhos personalizados (vazio = padrão)",
  quitCompletely: "Encerrar AI Usage Monitor completamente",

  diagNotes: {
    chatgpt:
      "Consulta a sessão OAuth local do Codex CLI (~/.codex/auth.json). Respeita apenas as janelas efetivamente retornadas pelo plano atual.",
    claude:
      "Usa o token OAuth local do Claude Code (~/.claude/.credentials.json). O endpoint possui rate limit; recomenda-se intervalo >= 5 min.",
    gemini:
      "Consulta as cotas de 5h e semanal via Antigravity CLI (agy usage --json) ou fallback OAuth do Gemini CLI (~/.gemini/oauth_creds.json).",
    deepseek:
      "A API DeepSeek oferece saldo oficial (/user/balance), mas não expõe histórico de tokens. Contabiliza proxy local, CSVs oficiais (amount/cost) ou OpenCode.",
  },
};

const en: Translations = {
  refreshTooltip: "Refresh data (Ctrl+R)",
  compactExpandTooltip: "Expand to normal mode (Ctrl+M)",
  compactCollapseTooltip: "Compact summary mode (Ctrl+M)",
  themeLightTooltip: "Theme: Light (click to cycle)",
  themeDarkTooltip: "Theme: Dark (click to cycle)",
  themeAutoTooltip: "Theme: Auto (Windows)",
  settingsTooltip: "Settings (Ctrl+,)",
  hideTooltip: "Hide to tray (Esc)",
  activeCount: (a, t) => `${a}/${t} active`,
  updating: "Updating...",
  neverUpdated: "Never updated",
  updatedNow: "Updated just now",
  secondsAgo: (s) => `${s}s ago`,
  minutesAgo: (m) => `${m}m ago`,
  atTime: (time) => `At ${time}`,

  noActiveProviders: "No providers are currently enabled.",
  noActiveProvidersCompact: "No active providers.",
  configureProviders: "Configure providers",
  activateAction: "Enable",

  window5h: "5h window",
  windowWeekly: "Weekly limit",
  window24h: "24h window",
  usedUnit: "used",
  availableUnit: "available",
  limitReachedUnit: "limit reached",
  exhaustedUnit: "exhausted",
  remainingShort: (pct) => `${pct} left`,
  usedShort: (pct) => `${pct} used`,
  availableShortSuffix: " avail.",
  notAvailable: "Not available",
  metricNotProvided: "Metric not provided",
  resetUnknown: "Reset time unknown",
  resettingSoon: "Resetting soon",
  resetsOn: (weekday, time) => `Resets ${weekday} ${time}`,
  resetsInHoursMins: (h, m, time) => `Resets in ${h}h ${m}m · ${time}`,
  resetsInHours: (h, time) => `Resets in ${h}h · ${time}`,
  resetsInMins: (m, time) => `Resets in ${m}m · ${time}`,
  cacheBadge: "Cached",
  showingCachedTooltip: "Showing last saved snapshot",
  refreshProviderTooltip: (name) => `Refresh ${name}`,
  showDetails: "Show details",
  hideDetails: "Hide details",
  unavailableFallbackMsg: "Usage data is currently unavailable.",
  configureAction: "Configure",
  diagnosticLabel: "Diagnostic",

  status: {
    connected: "Connected",
    local_only: "Local capture",
    expired: "Session expired",
    unconfigured: "Not configured",
    unavailable: "Unavailable",
    error: "Error",
  },
  statusLocalShort: "Local",
  statusHidden: "Hidden",
  statusDisabled: "Disabled",

  currentWeek: "Current week",
  last30Days: "Last 30 days",
  weekShort: "Wk",
  monthShort: "30d",
  tokensUnit: "tokens",
  reqUnit: "req",
  sunMidnight: "Sun 00:00",
  sunMidnightToNow: "Sun 00:00 → now",
  sunRangePrefix: (day) => `Sun ${day} 00:00 → now`,
  rollingWindow: "Rolling 30d",
  rollingWindowShort: "Rolling 30d",
  inputLabel: "Input",
  outputLabel: "Output",
  cacheLabel: "Cache",
  totalLabel: "Total",
  costLabel: "Cost",
  modelsInPeriod: "Models in period",
  noCallsCaptured: "No calls captured",
  baseUrlProxy: "Base URL (Proxy)",
  copyProxyTooltip: "Copy local DeepSeek proxy URL",
  viewModelsAndProxy: "View models & proxy",
  officialBalanceTooltip: (cur) => `Official balance (${cur})`,
  captureNoteProxyAndOpencode: (url) =>
    `Local capture active (proxy ${url} + OpenCode + CSVs). Counts only locally captured or imported calls.`,
  captureNoteProxyOnly: (url) =>
    `Local proxy active at ${url}. Counts calls routed through the proxy and imported official CSVs (amount/cost).`,
  captureNoteOpencodeOnly:
    "Counts imported CSVs and local OpenCode sessions (DeepSeek API does not expose retroactive token history).",
  captureNoteNone:
    "DeepSeek API does not expose retroactive token history. Enable the local proxy or import official CSVs (amount/cost).",

  backToPanel: "Back to panel",
  saving: "Saving...",
  sectionAppearance: "Appearance",
  languageLabel: "Language",
  languageHint: "Português (default), English, or Español",
  themeLabel: "Interface theme",
  themeHint: "Auto follows your Windows appearance preference",
  themeLight: "Light",
  themeDark: "Dark",
  themeAuto: "Auto",
  compactModeLabel: "Compact mode",
  compactModeHint: "Micro-compact window (~80% smaller) with essential metrics",
  showRemainingLabel: "Show available quota",
  showRemainingHint: "Highlights remaining quota percentage instead of consumed",

  sectionProviders: "Visible providers",
  providerChatgptHint: "Local Codex CLI session (~/.codex/auth.json)",
  providerClaudeHint: "Local Claude Code session (~/.claude/.credentials.json)",
  providerGeminiHint: "Antigravity CLI (agy usage) or Gemini CLI",
  providerDeepseekHint: "Local token proxy, CSV import & official balance",

  sectionMascot: "Mascot",
  mascotEnabledLabel: "Enable mascot",
  mascotEnabledHint: "Shows the animated ghost inside the app or on the desktop",
  mascotModeLabel: "Display mode",
  mascotModeHint: "Inside the app window or roaming free on the desktop",
  mascotModeDisabled: "Disabled",
  mascotModeWindow: "In window",
  mascotModeDesktop: "Desktop",
  mascotSpeedLabel: "Speed",
  mascotSpeedSlow: "Slow",
  mascotSpeedNormal: "Normal",
  mascotSpeedFast: "Fast",
  mascotSizeLabel: "Size",
  mascotSizeSmall: "Small",
  mascotSizeMedium: "Medium",
  mascotSizeLarge: "Large",
  mascotMovementLabel: "Movement",
  mascotMovementHintActive: "Active · roams autonomously",
  mascotMovementHintPaused: "Paused · stays at current position",
  mascotCursorLabel: "Cursor reactions",
  mascotCursorHint: "Follows your cursor with its eyes and leans curiously",
  mascotEventsLabel: "App event reactions",
  mascotEventsHint: "Reacts subtly to refreshes and connection errors",
  mascotRandomLabel: "Random behaviors",
  mascotRandomHint: "Hops, spins, peeks, and spontaneous little expressions",

  sectionMonitoring: "Monitoring & Windows",
  autoRefreshLabel: "Auto-refresh",
  autoRefreshHint: "Polls in the background without blocking the UI",
  intervalLabel: "Interval",
  intervalHint: "5 min recommended to avoid HTTP 429 limits",
  startWithWindowsLabel: "Start with Windows",
  startWithWindowsHint: "Current user registry entry (HKCU)",
  startMinimizedLabel: "Start minimized to tray",
  startMinimizedHint: "Keeps tray icon active without opening the popup",
  alwaysOnTopLabel: "Always on top",
  alwaysOnTopHint: "Keeps the window floating above other applications",

  sectionDeepseek: "DeepSeek API",
  localProxyLabel: "Local capture proxy",
  localProxyHint: "Point your base_url here to record real tokens automatically",
  localEndpointLabel: "Local endpoint",
  proxyActiveHint: "Active · forwards to api.deepseek.com",
  proxyStartingHint: "Starting...",
  includeOpencodeLabel: "Include OpenCode sessions",
  includeOpencodeHint: "Reads DeepSeek models from local OpenCode DB (read-only)",
  apiKeyLabel: "API Key (optional · checks official balance)",
  apiKeyHintSaved: "Encrypted locally via Windows DPAPI. Key configured.",
  apiKeyHintEmpty: "Encrypted locally via Windows DPAPI. No key saved.",
  apiKeyPlaceholderReplace: "Replace saved key (sk-...)",
  saveButton: "Save",
  removeKeyTooltip: "Remove saved key",
  apiKeySaving: "Saving with Windows DPAPI...",
  apiKeySaved: "Key encrypted and saved.",
  apiKeyRemoved: "Key removed.",
  importCsvLabel: "Import CSV history",
  importCsvHint: "Supports official DeepSeek amount-*.csv & cost-*.csv (select both)",
  importingCsv: "Importing CSV...",
  csvKindAmount: "Tokens",
  csvKindCost: "Cost",
  csvKindGeneric: "CSV",
  csvNewCount: (n) => `${n} new`,
  csvUpdatedCount: (n) => `${n} updated`,
  csvSameCount: (n) => `${n} unchanged`,
  csvZeroRecords: "0 records",

  sectionDiagnostics: "Integration status",
  pathsToggleShow: "Paths",
  pathsToggleHide: "Hide paths",
  sessionDetected: "Session detected",
  noLocalSession: "No local session",
  customPathsTitle: "Custom paths (empty = default)",
  quitCompletely: "Quit AI Usage Monitor completely",

  diagNotes: {
    chatgpt:
      "Reads local Codex CLI OAuth session (~/.codex/auth.json). Displays only windows actually returned by your plan.",
    claude:
      "Uses local Claude Code OAuth token (~/.claude/.credentials.json). Endpoint is rate-limited; interval >= 5 min recommended.",
    gemini:
      "Queries 5h & weekly quotas via Antigravity CLI (agy usage --json) or Gemini CLI OAuth fallback (~/.gemini/oauth_creds.json).",
    deepseek:
      "DeepSeek API exposes official balance (/user/balance) only. Token history comes from local proxy, official CSVs (amount/cost), or OpenCode.",
  },
};

const es: Translations = {
  refreshTooltip: "Actualizar datos (Ctrl+R)",
  compactExpandTooltip: "Expandir al modo normal (Ctrl+M)",
  compactCollapseTooltip: "Modo resumido compacto (Ctrl+M)",
  themeLightTooltip: "Tema: Claro (clic para cambiar)",
  themeDarkTooltip: "Tema: Oscuro (clic para cambiar)",
  themeAutoTooltip: "Tema: Automático (Windows)",
  settingsTooltip: "Configuración (Ctrl+,)",
  hideTooltip: "Ocultar en la bandeja (Esc)",
  activeCount: (a, t) => `${a}/${t} activos`,
  updating: "Actualizando...",
  neverUpdated: "Nunca actualizado",
  updatedNow: "Actualizado ahora",
  secondsAgo: (s) => `Hace ${s}s`,
  minutesAgo: (m) => `Hace ${m} min`,
  atTime: (time) => `A las ${time}`,

  noActiveProviders: "No hay proveedores habilitados en el panel.",
  noActiveProvidersCompact: "Sin proveedores activos.",
  configureProviders: "Configurar proveedores",
  activateAction: "Activar",

  window5h: "Ventana 5h",
  windowWeekly: "Límite semanal",
  window24h: "Ventana 24h",
  usedUnit: "usado",
  availableUnit: "disponible",
  limitReachedUnit: "límite alcanzado",
  exhaustedUnit: "agotado",
  remainingShort: (pct) => `${pct} rest.`,
  usedShort: (pct) => `${pct} usado`,
  availableShortSuffix: " disp.",
  notAvailable: "No disponible",
  metricNotProvided: "Métrica no disponible",
  resetUnknown: "Reinicio no informado",
  resettingSoon: "Reiniciando pronto",
  resetsOn: (weekday, time) => `Reinicia ${weekday}. ${time}`,
  resetsInHoursMins: (h, m, time) => `Reinicia en ${h}h ${m}m · ${time}`,
  resetsInHours: (h, time) => `Reinicia en ${h}h · ${time}`,
  resetsInMins: (m, time) => `Reinicia en ${m}m · ${time}`,
  cacheBadge: "Caché",
  showingCachedTooltip: "Mostrando último dato guardado",
  refreshProviderTooltip: (name) => `Actualizar ${name}`,
  showDetails: "Ver detalles",
  hideDetails: "Ocultar detalles",
  unavailableFallbackMsg: "Datos de consumo no disponibles por el momento.",
  configureAction: "Configurar",
  diagnosticLabel: "Diagnóstico",

  status: {
    connected: "Conectado",
    local_only: "Captura local",
    expired: "Sesión expirada",
    unconfigured: "No configurado",
    unavailable: "No disponible",
    error: "Error",
  },
  statusLocalShort: "Local",
  statusHidden: "Oculto",
  statusDisabled: "Desactivado",

  currentWeek: "Semana actual",
  last30Days: "Últimos 30 días",
  weekShort: "Sem",
  monthShort: "30d",
  tokensUnit: "tokens",
  reqUnit: "req",
  sunMidnight: "Dom 00:00",
  sunMidnightToNow: "Dom 00:00 → ahora",
  sunRangePrefix: (day) => `Dom ${day} 00:00 → ahora`,
  rollingWindow: "Ventana móvil",
  rollingWindowShort: "Ventana móvil 30d",
  inputLabel: "Entrada",
  outputLabel: "Salida",
  cacheLabel: "Caché",
  totalLabel: "Total",
  costLabel: "Costo",
  modelsInPeriod: "Modelos en el período",
  noCallsCaptured: "Ninguna llamada capturada",
  baseUrlProxy: "Base URL (Proxy)",
  copyProxyTooltip: "Copiar URL del proxy local DeepSeek",
  viewModelsAndProxy: "Ver modelos y proxy",
  officialBalanceTooltip: (cur) => `Saldo oficial (${cur})`,
  captureNoteProxyAndOpencode: (url) =>
    `Captura local activa (proxy ${url} + OpenCode + CSVs). Contabiliza solo llamadas capturadas localmente o importadas.`,
  captureNoteProxyOnly: (url) =>
    `Proxy local activo en ${url}. Contabiliza llamadas enrutadas por el proxy y CSVs oficiales importados (amount/cost).`,
  captureNoteOpencodeOnly:
    "Contabiliza CSVs importados y sesiones locales de OpenCode (la API DeepSeek no expone historial retroactivo).",
  captureNoteNone:
    "La API DeepSeek no expone historial retroactivo de tokens. Activa el proxy local o importa los CSVs oficiales (amount/cost).",

  backToPanel: "Volver al panel",
  saving: "Guardando...",
  sectionAppearance: "Apariencia",
  languageLabel: "Idioma",
  languageHint: "Português (predeterminado), English o Español",
  themeLabel: "Tema de la interfaz",
  themeHint: "Automático sigue la preferencia de Windows",
  themeLight: "Claro",
  themeDark: "Oscuro",
  themeAuto: "Automático",
  compactModeLabel: "Modo resumido",
  compactModeHint: "Ventana microcompacta (~80% menor) con resumen esencial",
  showRemainingLabel: "Mostrar límite disponible",
  showRemainingHint: "Destaca el porcentaje restante en lugar del consumido",

  sectionProviders: "Proveedores visibles",
  providerChatgptHint: "Sesión local Codex CLI (~/.codex/auth.json)",
  providerClaudeHint: "Sesión local Claude Code (~/.claude/.credentials.json)",
  providerGeminiHint: "Antigravity CLI (agy usage) o Gemini CLI",
  providerDeepseekHint: "Proxy local de tokens, CSV y saldo oficial",

  sectionMascot: "Mascota",
  mascotEnabledLabel: "Activar mascota",
  mascotEnabledHint: "Muestra el fantasmita animado en la app o en el escritorio",
  mascotModeLabel: "Modo de visualización",
  mascotModeHint: "Dentro de la ventana o libre en el escritorio",
  mascotModeDisabled: "Desactivado",
  mascotModeWindow: "En ventana",
  mascotModeDesktop: "Escritorio",
  mascotSpeedLabel: "Velocidad",
  mascotSpeedSlow: "Lenta",
  mascotSpeedNormal: "Normal",
  mascotSpeedFast: "Rápida",
  mascotSizeLabel: "Tamaño",
  mascotSizeSmall: "Pequeño",
  mascotSizeMedium: "Mediano",
  mascotSizeLarge: "Grande",
  mascotMovementLabel: "Movimiento",
  mascotMovementHintActive: "Activado · pasea de forma autónoma",
  mascotMovementHintPaused: "Pausado · permanece en su posición actual",
  mascotCursorLabel: "Reacciones al cursor",
  mascotCursorHint: "Sigue el cursor con la mirada y muestra curiosidad",
  mascotEventsLabel: "Reacciones a eventos de la app",
  mascotEventsHint: "Reacciona discretamente a actualizaciones y errores",
  mascotRandomLabel: "Comportamientos aleatorios",
  mascotRandomHint: "Saltitos, giros, asomadas y expresiones espontáneas",

  sectionMonitoring: "Monitoreo y Windows",
  autoRefreshLabel: "Actualización automática",
  autoRefreshHint: "Consulta en segundo plano sin bloquear la interfaz",
  intervalLabel: "Intervalo",
  intervalHint: "Recomendado 5 min para evitar límites 429",
  startWithWindowsLabel: "Iniciar con Windows",
  startWithWindowsHint: "Registro del usuario actual (HKCU)",
  startMinimizedLabel: "Iniciar minimizado en bandeja",
  startMinimizedHint: "Mantiene el icono activo sin abrir el popup",
  alwaysOnTopLabel: "Siempre visible",
  alwaysOnTopHint: "Mantiene la ventana por encima de otras aplicaciones",

  sectionDeepseek: "DeepSeek API",
  localProxyLabel: "Proxy local de captura",
  localProxyHint: "Apunta base_url aquí para registrar tokens reales automáticamente",
  localEndpointLabel: "Endpoint local",
  proxyActiveHint: "Activo · reenvía a api.deepseek.com",
  proxyStartingHint: "Iniciando...",
  includeOpencodeLabel: "Incluir sesiones de OpenCode",
  includeOpencodeHint: "Lee modelos DeepSeek en la BD local de OpenCode (solo lectura)",
  apiKeyLabel: "Clave API (opcional · consulta saldo oficial)",
  apiKeyHintSaved: "Cifrada localmente con Windows DPAPI. Clave configurada.",
  apiKeyHintEmpty: "Cifrada localmente con Windows DPAPI. Sin clave guardada.",
  apiKeyPlaceholderReplace: "Reemplazar clave guardada (sk-...)",
  saveButton: "Guardar",
  removeKeyTooltip: "Eliminar clave guardada",
  apiKeySaving: "Guardando con Windows DPAPI...",
  apiKeySaved: "Clave cifrada y guardada.",
  apiKeyRemoved: "Clave eliminada.",
  importCsvLabel: "Importar historial CSV",
  importCsvHint: "Acepta amount-*.csv y cost-*.csv de DeepSeek (puedes seleccionar ambos)",
  importingCsv: "Importando CSV...",
  csvKindAmount: "Tokens",
  csvKindCost: "Costo",
  csvKindGeneric: "CSV",
  csvNewCount: (n) => `${n} nuevos`,
  csvUpdatedCount: (n) => `${n} actualizados`,
  csvSameCount: (n) => `${n} iguales`,
  csvZeroRecords: "0 registros",

  sectionDiagnostics: "Estado de integraciones",
  pathsToggleShow: "Rutas",
  pathsToggleHide: "Ocultar rutas",
  sessionDetected: "Sesión detectada",
  noLocalSession: "Sin sesión local",
  customPathsTitle: "Rutas personalizadas (vacío = predeterminado)",
  quitCompletely: "Cerrar AI Usage Monitor completamente",

  diagNotes: {
    chatgpt:
      "Consulta la sesión OAuth local de Codex CLI (~/.codex/auth.json). Muestra solo las ventanas devueltas por tu plan.",
    claude:
      "Usa el token OAuth local de Claude Code (~/.claude/.credentials.json). El endpoint tiene límite de tasa; se recomienda intervalo >= 5 min.",
    gemini:
      "Consulta cuotas de 5h y semanal vía Antigravity CLI (agy usage --json) o respaldo OAuth de Gemini CLI (~/.gemini/oauth_creds.json).",
    deepseek:
      "La API DeepSeek solo expone saldo oficial (/user/balance). El historial proviene del proxy local, CSVs oficiales (amount/cost) u OpenCode.",
  },
};

export const TRANSLATIONS: Record<Language, Translations> = { pt, en, es };

export function getTranslations(lang: Language): Translations {
  return TRANSLATIONS[lang] ?? TRANSLATIONS.pt;
}

export function localizeWindowLabel(windowKind: string, fallback: string, t: Translations): string {
  switch (windowKind) {
    case "five_hour":
      return t.window5h;
    case "weekly":
      return t.windowWeekly;
    case "daily":
      return t.window24h;
    default:
      return fallback;
  }
}
