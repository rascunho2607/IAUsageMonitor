# Privacidade, Segurança e Armazenamento — AI Usage Monitor

Este documento descreve exatamente quais dados o aplicativo armazena, como protege credenciais, quais conexões de rede realiza e como remover todos os dados locais.

---

## 1. Telemetria e servidores externos

- **Não existe telemetria.** O aplicativo não possui analytics, rastreamento de uso, envio de logs de erro nem servidores próprios.
- **Não há intermediários:** todas as requisições HTTP saem diretamente do seu computador para os endpoints oficiais ou internos dos provedores configurados.

### Mapa completo de conexões de rede realizadas pelo aplicativo

| Destino | Quando é chamado | Dados enviados |
| :--- | :--- | :--- |
| `https://chatgpt.com/backend-api/wham/usage` | Durante atualização do ChatGPT (se `~/.codex/auth.json` existir) | Token OAuth Bearer e `ChatGPT-Account-Id` da sessão local |
| `https://auth.openai.com/oauth/token` | Somente quando o endpoint acima retorna `HTTP 401` e há `refresh_token` | `refresh_token` e `client_id` do Codex CLI |
| `https://api.anthropic.com/api/oauth/usage` | Durante atualização do Claude (se `~/.claude/.credentials.json` existir) | Token OAuth Bearer e cabeçalho `anthropic-beta` |
| `https://cloudcode-pa.googleapis.com/v1internal:loadCodeAssist` e `...:retrieveUserQuota` | Durante atualização do Gemini (se `~/.gemini/oauth_creds.json` existir) | Token OAuth Bearer e `project` (quando resolvido) |
| `https://oauth2.googleapis.com/token` | Somente quando o token Gemini está expirado e há `refresh_token` + credenciais de cliente | `refresh_token`, `client_id`, `client_secret` |
| `https://api.deepseek.com/user/balance` | Somente se você cadastrar uma chave da API DeepSeek | Cabeçalho `Authorization: Bearer <sua-chave>` |
| `https://api.deepseek.com/*` (via proxy local) | Somente quando um cliente local envia requisições para `http://127.0.0.1:43118` | A própria requisição do seu cliente é repassada integralmente à DeepSeek |

> O proxy local do DeepSeek escuta exclusivamente em `127.0.0.1` (*loopback* local) — não fica exposto na sua rede local nem na internet. Além disso, o proxy **não grava o texto dos prompts nem das respostas** no banco de dados: armazena apenas metadados de consumo (`model`, `request_id`, timestamp e contagens numéricas de tokens).

---

## 2. O que é armazenado localmente e onde fica

Todos os dados persistidos pelo aplicativo ficam em um único banco **SQLite** (modo WAL):

```text
%LOCALAPPDATA%\AIUsageMonitor\usage.db
```

(Arquivos temporários de journal SQLite `usage.db-wal` e `usage.db-shm` podem coexistir na mesma pasta enquanto o aplicativo estiver aberto.)

### Conteúdo das tabelas no SQLite
- **`settings`:** preferências do aplicativo (tema, intervalo de atualização, flags de inicialização, estado/porta do proxy, flag do OpenCode e caminhos customizados de sessão).
- **`secrets`:** chave opcional da API DeepSeek armazenada como *blob* binário criptografado via Windows DPAPI.
- **`provider_snapshots`:** último JSON consolidado de métricas (percentuais e horários de reinício) de cada provedor de assinatura para exibição imediata e fallback em caso de erro temporário.
- **`provider_history`:** série histórica enxuta (`provider`, `fetched_at`, `status`, `primary_used`, `weekly_used`).
- **`deepseek_usage_events`:** registros numéricos deduplicados de tokens (`event_key`, `source`, `occurred_at`, `model`, `input_tokens`, `output_tokens`, `cache_read_tokens`, `cache_write_tokens`, `total_tokens`, `request_count`, `request_id`). Nenhum conteúdo de mensagem/prompt é salvo.
- **`deepseek_cost_events`:** registros numéricos deduplicados de custo diário importados de `cost-*.csv` (`event_key`, `occurred_at`, `model`, `wallet_type`, `cost`, `currency`).

---

## 3. Proteção de credenciais

1. **Nenhuma senha é solicitada:** o aplicativo nunca pede e-mail ou senha de nenhuma conta.
2. **Sessões OAuth de CLIs em modo somente leitura:** os arquivos `~/.codex/auth.json`, `~/.claude/.credentials.json` e `~/.gemini/oauth_creds.json` são apenas lidos no momento da consulta e nunca são copiados para o banco do AI Usage Monitor.
3. **Criptografia Windows DPAPI (`src-tauri/src/secrets.rs`):**
   - A chave opcional da API DeepSeek é criptografada com `CryptProtectData` (`CRYPTPROTECT_UI_FORBIDDEN`) antes de ser gravada na tabela `secrets`.
   - O material criptografado é vinculado à conta de usuário atual do Windows — outro usuário ou outra máquina não consegue descriptografar o blob.
   - A chave nunca é salva em texto aberto e não é retornada ao frontend após ser salva (o frontend recebe apenas o booleano `hasApiKey`).

---

## 4. Entrada no Registro do Windows

Quando a opção **Iniciar com o Windows** é ativada:
- Chave: `HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Run`
- Valor: `AIUsageMonitor`
- Conteúdo: `"<caminho-do-executável>" --autostart`

Ao desativar a opção nas Configurações, o valor `AIUsageMonitor` é removido imediatamente do registro.

---

## 5. Como apagar todos os dados locais

Para remover completamente todos os dados e rastros locais do aplicativo:

1. Se **Iniciar com o Windows** estiver ativo, desative-o em **Configurações → Monitoramento e Windows** (ou remova o valor `AIUsageMonitor` em `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`).
2. Encerre o aplicativo completamente clicando com o botão direito no ícone da bandeja → **Sair**.
3. Exclua a pasta de dados locais:
   ```powershell
   Remove-Item -Recurse -Force "$env:LOCALAPPDATA\AIUsageMonitor"
   ```
4. Caso queira remover apenas a chave da API DeepSeek mantendo o histórico, use o ícone de lixeira ao lado do campo de chave em **Configurações → DeepSeek API**.
