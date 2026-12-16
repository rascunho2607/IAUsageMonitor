# Integrações — AI Usage Monitor

Este documento descreve exatamente como cada provedor é consultado no código atual, quais endpoints são chamados, quais métricas são extraídas, como os períodos do DeepSeek são calculados e quais limitações técnicas existem.

---

## Visão geral das fontes de dados

Cada provedor está isolado em seu próprio módulo dentro de `src-tauri/src/providers/`. Uma falha, mudança de schema ou expiração de sessão em um provedor nunca afeta os demais.

| Provedor | Módulo | Tipo de endpoint | Refresh automático de token |
| :--- | :--- | :--- | :--- |
| ChatGPT Pro | `src-tauri/src/providers/chatgpt.rs` | Interno (OpenAI / Codex CLI) | Sim (em memória, via `refresh_token`) |
| Claude Pro | `src-tauri/src/providers/claude.rs` | Interno OAuth (Anthropic / Claude Code) | Não (requer `claude login`) |
| Gemini AI Pro | `src-tauri/src/providers/gemini.rs` | Comando oficial (`agy usage --json`) + fallback interno (`cloudcode-pa`) | Gerenciado pelo `agy` CLI (ou refresh OAuth no fallback) |
| DeepSeek API | `src-tauri/src/providers/deepseek.rs` + `src-tauri/src/proxy.rs` | Oficial (`/user/balance`) + Proxy/CSV/OpenCode locais | N/A (API Key estática via DPAPI) |

---

## 1. ChatGPT Pro (`chatgpt.rs`)

### Origem da autenticação
- Lê `~/.codex/auth.json` (ou caminho customizado em Configurações).
- Utiliza os campos `tokens.access_token`, `tokens.refresh_token` e `tokens.account_id`.

### Endpoints utilizados
- **Consulta de uso:** `GET https://chatgpt.com/backend-api/wham/usage`
  - Cabeçalhos enviados: `Authorization: Bearer <access_token>`, `Accept: application/json`, `User-Agent: codex-cli/0.1.0` e `ChatGPT-Account-Id: <account_id>` (quando presente).
- **Renovação em caso de HTTP 401:** `POST https://auth.openai.com/oauth/token` (`grant_type=refresh_token`).
  - O novo token é usado apenas em memória na consulta atual — o aplicativo **não modifica** o arquivo `auth.json` do usuário.

### Dados extraídos
- `plan_type` → badge do plano (`Pro`, `Plus`, `Team`, `Enterprise`, `Free`).
- `rate_limit.primary_window` e `rate_limit.secondary_window`:
  - Classificados dinamicamente por `limit_window_seconds`:
    - Entre `14.400s` e `21.600s` (~5h) → exibido como **Janela 5h**.
    - `>= 500.000s` (~7d) → exibido como **Limite semanal**.
    - Entre `80.000s` e `90.000s` (~24h) → exibido como **Janela 24h**.
    - Outras durações → rótulo dinâmico em horas ou dias (`Janela Xh` / `Janela Xd`).
  - **Regra de fidelidade:** o aplicativo **nunca inventa** uma janela de 5 horas caso o plano retorne apenas limite semanal.
- Fallback para `spend_control.individual_limit` quando `rate_limit` não retorna limite semanal.
- `model_usage` → exibido no painel expansível de detalhes (ex.: disponibilidade por modelo).

### Limitações conhecidas
- `chatgpt.com/backend-api/wham/usage` é um endpoint interno utilizado por clientes oficiais da OpenAI (Codex CLI / ChatGPT Desktop), não uma API pública versionada. Alterações de contrato da OpenAI podem exigir atualização do parser.
- Caso o `refresh_token` seja revogado ou expirado, será necessário reautenticar com `codex login`.

---

## 2. Claude Pro (`claude.rs`)

### Origem da autenticação
- Lê `~/.claude/.credentials.json` (ou caminho customizado), especificamente o objeto `claudeAiOauth` (`accessToken`, `expiresAt`, `subscriptionType`).

### Endpoint utilizado
- **Consulta de uso:** `GET https://api.anthropic.com/api/oauth/usage`
  - Cabeçalhos enviados: `Authorization: Bearer <accessToken>`, `anthropic-beta: oauth-2025-04-20`, `User-Agent: claude-code/2.1.0`, `Accept: application/json`.

### Dados extraídos
- `five_hour` → **Janela 5h** (prioriza `utilization_precise`, com fallback para `utilization`; horário em `resets_at`).
- `seven_day` → **Limite semanal** (`utilization_precise` / `utilization` e `resets_at`).
- `subscriptionType` → badge do plano (`Pro`, `Max`, `Team`, `Enterprise`).
- `seven_day_breakdown.rows`, `seven_day_sonnet` e `seven_day_opus` → exibidos no detalhamento expansível quando presentes e maiores que zero.

### Limitações conhecidas
- **Rate limit (HTTP 429):** a Anthropic aplica limite rigoroso de requisições em `/api/oauth/usage`. Ao receber `429`, o monitor preserva o último snapshot válido do SQLite com o selo **Cache** e informa o motivo sem perder dados. Recomenda-se intervalo de atualização `>= 5 min`.
- **Expiração local:** o monitor verifica `expiresAt` antes de chamar a API e sinaliza **Sessão expirada** quando vencido. A renovação automática do token OAuth do Claude ainda não está implementada; reautentique via `claude login`.

---

## 3. Gemini AI Pro (`gemini.rs`)

### Prioridade 1: Antigravity CLI (`agy usage --json`)
- Detecta automaticamente `agy.exe` (`~/.gemini/bin/agy.exe`, `~/.local/bin/agy.exe`, `%LOCALAPPDATA%\Programs\Antigravity\agy.exe`, `PATH` ou caminho customizado `.exe`).
- Executa `agy usage --json` de forma assíncrona com `CREATE_NO_WINDOW` (sem janela de console) e timeout de 15 segundos.
- Lê `command.data.groups`:
  - Seleciona o grupo principal (`Gemini Models`) para mapear os buckets `window == "5h"` (**Janela 5h**) e `window == "weekly"` (**Limite semanal**), convertendo `remaining_fraction` em `used_percent = (1.0 - remaining_fraction) * 100.0` e preservando `reset_time`.
  - Lista todos os grupos/janelas retornados (incluindo grupos de modelos de terceiros como *Claude and GPT models*) no detalhamento expansível.

### Prioridade 2 (fallback): Gemini CLI (`~/.gemini/oauth_creds.json`)
- Quando `agy` não está instalado ou não está autenticado e `~/.gemini/oauth_creds.json` existe:
  1. **Renovação OAuth (quando expirado e credenciais de cliente disponíveis):** `POST https://oauth2.googleapis.com/token`.
  2. **Descoberta de projeto e plano:** `POST https://cloudcode-pa.googleapis.com/v1internal:loadCodeAssist`.
  3. **Consulta de cotas:** `POST https://cloudcode-pa.googleapis.com/v1internal:retrieveUserQuota`.
- Converte `remainingFraction` de cada bucket em percentual utilizado e infere o rótulo pela distância até `resetTime`.

### Limitações conhecidas
- No modo `agy usage --json`, o comando exige conta assinante (não funciona quando autenticado apenas com chave bruta da Gemini API).
- No fallback via `oauth_creds.json`, se a API não retornar um bucket semanal, o aplicativo exibe explicitamente `"Não disponível"` em **Limite semanal** (nunca `0%`).

---

## 4. DeepSeek API (`deepseek.rs` e `proxy.rs`)

### O que é oficial vs. o que é local
- **Oficial:** `GET https://api.deepseek.com/user/balance` (requer chave da API salva via DPAPI). Retorna `is_available`, `currency` (prioriza `USD` quando múltiplas moedas existem) e `total_balance`.
- **Não existe endpoint oficial de histórico de tokens:** a DeepSeek não oferece API pública para listar tokens consumidos por dia, semana ou mês.

### Mecanismos locais de coleta
1. **Proxy HTTP local transparente (`proxy.rs`):**
   - Escuta em `http://127.0.0.1:<porta>` (padrão `43118`) e encaminha qualquer rota para `https://api.deepseek.com`.
   - **Respostas JSON padrão:** lê o corpo da resposta, extrai `id`, `model` e `usage`, grava no SQLite e devolve os bytes originais intactos ao cliente.
   - **Respostas em streaming SSE (`text/event-stream`):** repassa cada chunk em tempo real ao cliente sem bufferizar a resposta inteira, inspecionando as linhas `data: {...}` para capturar `id`, `model` e o objeto `usage` final.
   - **Separação de tokens de cache sem dupla contagem:** na API DeepSeek, `prompt_tokens` equivale a `prompt_cache_hit_tokens + prompt_cache_miss_tokens`. O proxy separa `input_tokens` usando `prompt_cache_miss_tokens` (ou `max(0, prompt_tokens - cache_hit)`) e grava `cache_read_tokens = prompt_cache_hit_tokens`, mantendo `total_tokens` fiel ao valor retornado pela API.
2. **Importação de CSV oficial do DeepSeek (`import_csv_content`):**
   - **Formato oficial `amount-*.csv`:** detectado pelas colunas `type` + `amount` + `start_time_iso`. Agrega todas as faixas de preço (`price`) do mesmo dia/modelo/chave/projeto separando `input_cache_miss_tokens` (entrada), `input_cache_hit_tokens` (cache), `output_tokens` (saída) e `request_count` (contagem exata de requisições), ignorando itens não-token (como `function_call`).
   - **Formato oficial `cost-*.csv`:** detectado pelas colunas `cost` + `currency` + `start_time_iso`. Persiste os custos diários em `deepseek_cost_events` e exibe o gasto consolidado na Semana atual e nos Últimos 30 dias.
   - **Fallback genérico:** continua aceitando CSVs tabulares com colunas de data/hora e tokens (`prompt_tokens`, `completion_tokens`, `cache_hit_tokens`, `total_tokens`).
3. **Sincronização opcional do OpenCode (`sync_opencode_deepseek`):**
   - Desativada por padrão. Quando habilitada, abre `%USERPROFILE%\.local\share\opencode\opencode.db` em modo `SQLITE_OPEN_READ_ONLY` e lê mensagens do tipo `assistant` cujo `model.id` ou `model.providerID` contenha `deepseek`.

### Cálculos de períodos (`db.rs`)
Todos os cálculos utilizam o **fuso horário local do sistema** (`chrono::Local`):

- **Semana atual (calendário, domingo a sábado):**
  - Calcula `days_since_sunday = now.weekday().num_days_from_sunday()` (Domingo = `0`, Segunda = `1`, ..., Sábado = `6`).
  - Define o início exato como **domingo às `00:00:00` no horário local** (`NaiveTime::MIN`).
  - Soma eventos com `occurred_at >= week_start AND occurred_at <= now`.
  - **Não** utiliza janela móvel de 7 dias.
- **Últimos 30 dias (janela móvel):**
  - Define o início como `now - 30 dias` (`Duration::days(30)`).
  - Soma eventos com `occurred_at >= rolling_start AND occurred_at <= now`.

### Estratégia antiduplicação
A tabela `deepseek_usage_events` usa `event_key TEXT PRIMARY KEY`:
- **Proxy:** `proxy:<response_id>` (ex.: `proxy:chatcmpl-...`). Retentativas ou múltiplos frames de streaming com o mesmo `id` acionam `ON CONFLICT(event_key) DO UPDATE` preservando `MAX(...)` de cada campo de token — nunca somando duas vezes. Se a resposta não trouxer `id`, gera chave determinística `proxy:anon:<sha256>`.
- **CSV oficial `amount-*.csv`:** `csv:ds-amount:<sha256>` sobre `occurred_at|model|api_key|project_id` — reimportar intervalos sobrepostos atualiza dias parciais via `MAX(...)` sem duplicar linhas.
- **CSV oficial `cost-*.csv`:** `csv:ds-cost:<sha256>` sobre `occurred_at|model|wallet_type|currency` na tabela `deepseek_cost_events`.
- **CSV genérico:** `csv:<sha256>` calculado sobre `occurred_at|model|input|output|cache|total`.
- **OpenCode:** `opencode:<message_id>`. Leituras subsequentes nunca duplicam mensagens já importadas.

---

## Preservação de dados em falhas

Para os provedores de assinatura (ChatGPT, Claude e Gemini), cada consulta bem-sucedida atualiza `provider_snapshots` e adiciona um registro em `provider_history`. Se uma atualização posterior falhar por erro de rede, indisponibilidade ou `HTTP 429`, o backend preserva as métricas do último snapshot válido marcando `stale = true` (exibido como badge **Cache**) junto da mensagem de erro — garantindo que o histórico nunca seja perdido.
