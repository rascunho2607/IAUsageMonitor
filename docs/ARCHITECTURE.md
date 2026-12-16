# Arquitetura — AI Usage Monitor

Este documento descreve a organização interna do projeto, a comunicação entre a interface e o backend Tauri, o ciclo de atualização assíncrona e o passo a passo para adicionar novos provedores.

---

## Visão geral

O **AI Usage Monitor** segue a arquitetura **Tauri v2**, separando estritamente:
- **Interface (`src/`):** React 19 + TypeScript + CSS puro (sem frameworks pesados de UI), renderizada pelo WebView2 nativo do Windows. Responsável apenas por exibição, interação, tema e formatação.
- **Core nativo (`src-tauri/src/`):** Rust + `tokio`, responsável por consultas HTTP assíncronas, leitura de sessões locais, criptografia Windows DPAPI, persistência SQLite, proxy HTTP local do DeepSeek, bandeja do Windows e agendador em segundo plano.

```text
┌─────────────────────────────────────────────────────────────────┐
│ Frontend (React + TypeScript · WebView2)                        │
│  App.tsx · SubscriptionRow · DeepSeekSection · SettingsView     │
│  CSS Monocromático (Light / Dark / Auto) · Inter embarcada      │
└───────────────────▲───────────────────────────┬─────────────────┘
                    │ Eventos Tauri             │ Comandos IPC
                    │ (`usage-updated`,         │ (`invoke(...)`)
                    │  `open-settings`)         ▼
┌─────────────────────────────────────────────────────────────────┐
│ Backend Tauri (Rust · tokio async runtime)                      │
│  lib.rs (AppState, Tray, Scheduler, IPC)                        │
│  ├── providers/ (chatgpt.rs, claude.rs, gemini.rs, deepseek.rs) │
│  ├── proxy.rs   (axum HTTP proxy em 127.0.0.1:43118)            │
│  ├── db.rs      (SQLite bundled · WAL · cálculos de período)    │
│  ├── secrets.rs (Windows DPAPI CryptProtectData)                │
│  └── windows_integration.rs (HKCU Run + AppsUseLightTheme)      │
└─────────────────────────────────────────────────────────────────┘
```

---

## Estrutura de arquivos

### Frontend (`src/`)
| Arquivo | Responsabilidade |
| :--- | :--- |
| `src/main.tsx` | Ponto de entrada; importa pesos `400/500/600` da fonte `@fontsource/inter` e `styles.css`. |
| `src/App.tsx` | Estado principal, assinatura de eventos Tauri, sincronização de tema (Claro/Escuro/Automático) e atalhos de teclado. |
| `src/types.ts` | Contratos TypeScript espelhando as structs `serde` (`camelCase`) do backend Rust. |
| `src/utils/format.ts` | Formatação de tokens (`K`/`M`/`B`), percentuais, contagem regressiva de reinício e tempo relativo. |
| `src/components/ProviderGlyphs.tsx` | Ícones SVG monocromáticos (`AppMark`, ChatGPT, Gemini, Claude, DeepSeek). |
| `src/components/CompactSummaryView.tsx` | Layout do modo resumido ultracompacto (296px de largura) para provedores ativos. |
| `src/components/SubscriptionRow.tsx` | Linha reutilizável para provedores de assinatura (janelas de cota, barras finas, estados de erro/cache e detalhes expansíveis). |
| `src/components/DeepSeekSection.tsx` | Bloco de consumo de tokens do DeepSeek (Semana atual vs. Últimos 30 dias, composição de tokens, breakdown por modelo e cópia da URL do proxy). |
| `src/components/SettingsView.tsx` | Painel de configurações, gerenciamento de API Key via DPAPI, importação de CSV e diagnóstico das integrações. |
| `src/styles.css` | Sistema visual monocromático baseado em variáveis CSS (`[data-theme="light"]` e `[data-theme="dark"]`). |

### Backend (`src-tauri/src/`)
| Arquivo | Responsabilidade |
| :--- | :--- |
| `src-tauri/src/main.rs` | Entry point do executável Windows (`windows_subsystem = "windows"` em release). |
| `src-tauri/src/lib.rs` | `AppState`, configuração da bandeja do sistema, posicionamento do popup, loop de atualização automática e handlers IPC. |
| `src-tauri/src/models.rs` | Modelos de domínio serializáveis (`DashboardState`, `SubscriptionProviderData`, `QuotaWindow`, `DeepSeekData`, `AppSettings`, etc.). |
| `src-tauri/src/db.rs` | Conexão SQLite embarcada (`rusqlite`), criação de schema, snapshots, segredos, eventos DeepSeek e cálculos de períodos locais. |
| `src-tauri/src/secrets.rs` | Wrapper seguro para Windows DPAPI (`CryptProtectData` / `CryptUnprotectData`). |
| `src-tauri/src/windows_integration.rs` | Chave `HKCU\...\Run` (iniciar com o Windows) e leitura do tema do Windows (`AppsUseLightTheme`). |
| `src-tauri/src/proxy.rs` | Servidor HTTP transparente em `axum` para interceptar o campo `usage` (JSON e SSE) do DeepSeek. |
| `src-tauri/src/providers/mod.rs` | Exportação dos provedores e helper `fallback_with_snapshot` (preserva último dado válido em falhas transitórias). |
| `src-tauri/src/providers/*.rs` | Módulos independentes para `chatgpt`, `claude`, `gemini` e `deepseek`. |

---

## Comunicação IPC (Frontend ↔ Backend)

A interface nunca faz requisições externas diretamente — todas as integrações ocorrem no backend Rust via comandos Tauri (`invoke`) e eventos reativos (`listen`):

### Comandos Tauri registrados em `src-tauri/src/lib.rs`
- `get_dashboard_state` → retorna o `DashboardState` atual em memória (pré-carregado do SQLite na inicialização para renderização instantânea).
- `refresh_all` → executa consulta concorrente (`tokio::join!`) de todos os provedores e emite `usage-updated`.
- `refresh_provider(provider_id)` → atualiza isoladamente `chatgpt`, `gemini`, `claude` ou `deepseek`.
- `get_settings` / `save_settings(new_settings)` → carrega e persiste `AppSettings`, sincroniza registro de inicialização do Windows, reinicia/para o proxy local e acorda o agendador (`Notify`).
- `set_deepseek_api_key(api_key)` / `clear_deepseek_api_key` → criptografa (DPAPI) ou remove a chave no SQLite e atualiza o saldo DeepSeek.
- `import_deepseek_csv(csv_content)` → importa CSV deduplicado por SHA-256 e atualiza os totais.
- `get_diagnostics` → retorna `Vec<IntegrationDiagnostic>` com status, caminho detectado, endpoint e último erro de cada provedor.
- `get_system_theme` → consulta o tema claro/escuro atual no registro do Windows.
- `set_window_layout` → redimensiona dinamicamente a janela nativa entre o modo normal, modo resumido compacto e tela de Configurações conforme os provedores ativos.
- `hide_to_tray` / `quit_app` → oculta o popup na bandeja ou encerra completamente o processo.

### Eventos emitidos pelo backend
- `usage-updated` (`DashboardState`) → disparado no início e fim de cada atualização global/individual e imediatamente sempre que o proxy local captura uma nova chamada DeepSeek.
- `open-settings` (`()`) → disparado ao clicar em **Configurações** no menu de contexto da bandeja.

---

## Atualizações automáticas e comportamento em segundo plano

1. Na inicialização (`setup` em `lib.rs`), o backend:
   - Carrega os snapshots salvos no SQLite (evitando tela vazia).
   - Configura o evento `WindowEvent::CloseRequested` para interceptar o fechamento da janela (`api.prevent_close()`) e apenas ocultá-la (`win.hide()`).
   - Inicia o proxy DeepSeek (se habilitado).
   - Dispara uma consulta inicial assíncrona (`perform_full_refresh`).
2. Um loop assíncrono em `tokio::spawn` aguarda o intervalo configurado (`refresh_interval_seconds`, limitado entre `60s` e `3600s`) usando `tokio::select!` com `schedule_notify.notified()`:
   - Quando o usuário altera o intervalo ou ativa/desativa a atualização automática nas Configurações, o agendador reage imediatamente sem reiniciar o app.
   - Quando a atualização automática está desativada, a tarefa permanece suspensa em `notified().await` consumindo 0% de CPU.
3. No frontend, um timer leve de 30 segundos apenas re-renderiza textos relativos (ex.: `"Há 2 min"` e contagem regressiva de reinício) sem disparar requisições HTTP.

---

## Como adicionar um novo provedor futuramente

O projeto foi estruturado para facilitar a inclusão de novos provedores mantendo isolamento completo:

1. **Criar o módulo do provedor:** adicione `src-tauri/src/providers/<novo_provedor>.rs` implementando:
   - `pub async fn fetch(client: &Client, settings: &AppSettings) -> SubscriptionProviderData` (ou uma struct dedicada se o modelo de cobrança for por tokens/créditos).
   - `pub fn diagnostic(settings: &AppSettings, current: &SubscriptionProviderData) -> IntegrationDiagnostic`.
   - Documente no topo do arquivo o tipo de endpoint (oficial vs. interno) e trate explicitamente `401/403`, `429`, timeouts e respostas incompletas.
2. **Registrar o módulo:** exporte-o em `src-tauri/src/providers/mod.rs`.
3. **Atualizar os modelos:** adicione o novo campo em `DashboardState` (e eventual caminho customizado em `AppSettings`) em `src-tauri/src/models.rs` e espelhe a tipagem em `src/types.ts`.
4. **Integrar no ciclo de atualização:**
   - Inclua a chamada no `tokio::join!` de `perform_full_refresh`, no `match` de `refresh_provider`, em `initial_dashboard` e em `get_diagnostics` em `src-tauri/src/lib.rs`.
   - Utilize `providers::fallback_with_snapshot` e `db.save_provider_snapshot` para preservar histórico em falhas.
5. **Adicionar glifo e renderização na UI:**
   - Adicione um glifo SVG estritamente monocromático em `src/components/ProviderGlyphs.tsx`.
   - Renderize um novo `<SubscriptionRow />` em `src/App.tsx` (ou componente dedicado se não seguir o modelo de cotas percentuais).
   - Se houver caminho de credenciais configurável, adicione o campo em `src/components/SettingsView.tsx`.
6. **Testar e documentar:** adicione testes unitários para o parser do novo provedor e atualize `README.md`, `docs/CONFIGURATION.md`, `docs/INTEGRATIONS.md` e `docs/PRIVACY.md`.
