# Solução de Problemas — AI Usage Monitor

Este guia cobre os problemas mais comuns de autenticação, atualização, proxy DeepSeek e integração com o Windows.

Sempre comece verificando **Configurações (`Ctrl+,`) → Estado das integrações**, onde cada provedor exibe se a sessão local foi detectada, o horário da última sincronização e o diagnóstico técnico exato.

---

## 1. Falha de autenticação ou "Não configurado"

### Sintoma
O card do provedor exibe `Não configurado` ou `Sessão local não encontrada`.

### Solução por provedor
- **ChatGPT Pro:** confirme se `~/.codex/auth.json` existe. Caso não exista, autentique via `codex login`.
- **Claude Pro:** confirme se `~/.claude/.credentials.json` existe. Caso não exista, autentique via `claude login`.
- **Gemini AI Pro:** confirme se `~/.gemini/oauth_creds.json` existe. Caso não exista, execute `npx @google/gemini-cli` e faça login com sua conta Google.
- **Arquivo em pasta diferente:** abra **Configurações → Estado das integrações → Caminhos** e informe o caminho completo do arquivo de credenciais.

---

## 2. Sessão expirada

### Sintoma
Status `Sessão expirada` ou diagnóstico `HTTP 401` / `HTTP 403`.

### Causa e solução
- **ChatGPT Pro:** o aplicativo tenta renovar automaticamente via `refresh_token` em memória; se a renovação também falhar, execute `codex login` novamente.
- **Claude Pro:** a renovação automática do token OAuth do Claude não está implementada. Execute `claude login` para gerar um novo token em `~/.claude/.credentials.json` e clique em atualizar (`Ctrl+R`).
- **Gemini AI Pro:** o refresh automático só ocorre se `client_id` e `client_secret` estiverem disponíveis (no arquivo `oauth_creds.json` ou nas variáveis de ambiente `GEMINI_OAUTH_CLIENT_ID` / `GEMINI_OAUTH_CLIENT_SECRET`). Caso contrário, execute `npx @google/gemini-cli` para renovar a sessão.
- **DeepSeek API (saldo):** a chave `sk-...` foi revogada ou digitada incorretamente. Salve uma chave válida em **Configurações → DeepSeek API**.

---

## 3. Provedor indisponível ou HTTP 429 (Claude / ChatGPT)

### Sintoma
Badge **Cache** exibido ao lado do provedor, com aviso `"Limite de consultas da API — aguardando próximo ciclo"` ou `"Serviço temporariamente inacessível"`.

### Causa e solução
- O endpoint `/api/oauth/usage` da Anthropic aplica *rate limit* rigoroso (`HTTP 429`) quando consultado em intervalos curtos ou quando outras ferramentas (como statuslines do Claude Code) também estão consultando o mesmo endpoint.
- Aumente o intervalo em **Configurações → Monitoramento e Windows → Intervalo** para **5 min** ou **10 min**.
- Evite clicar repetidamente no botão de atualização manual.
- O aplicativo preserva automaticamente o último snapshot válido em SQLite para que você não perca a visualização durante o bloqueio temporário.

---

## 4. Dados não atualizam automaticamente

### Verifique
1. Abra **Configurações (`Ctrl+,`)** e confirme se **Atualização automática** está ligada.
2. Verifique o rodapé do painel (`Atualizado agora` / `Há X min`) — o horário reflete o último ciclo concluído.
3. Clique no botão de atualizar no topo (`Ctrl+R`) para forçar uma consulta imediata.
4. Confira sua conexão de rede ou proxy corporativo (o cliente HTTP usa timeout de 20 segundos por requisição).

---

## 5. DeepSeek API aparece com `0 tokens` ou sem registros

### Causas comuns e soluções
1. **A DeepSeek não expõe histórico retroativo via API:** cadastrar apenas a chave `sk-...` consulta o **saldo oficial**, mas **não** preenche tokens passados.
2. **Proxy local não está sendo usado pelos seus clientes:**
   - Confirme em **Configurações → DeepSeek API** se **Proxy local de captura** está ligado e exibindo `Ativo · encaminha para api.deepseek.com`.
   - Aponte o `base_url` do seu SDK/cliente para `http://127.0.0.1:43118`.
3. **Chamadas em streaming sem `include_usage`:**
   - Ao usar `stream=True` no SDK OpenAI/DeepSeek, envie `stream_options={"include_usage": True}`; sem essa opção, a API DeepSeek não inclui o objeto `usage` no chunk final do SSE.
4. **Conflito de porta `43118`:**
   - Verifique no PowerShell se outro processo ocupa a porta:
     ```powershell
     Get-NetTCPConnection -LocalPort 43118 -ErrorAction SilentlyContinue
     ```
   - Encerre o processo conflitante e reative o proxy nas Configurações.
5. **Importação de histórico anterior:**
   - Exporte o CSV em `platform.deepseek.com` e importe em **Configurações → DeepSeek API → Importar histórico CSV**.
   - Se o erro indicar cabeçalhos não reconhecidos, compare com [`examples/deepseek-usage.example.csv`](examples/deepseek-usage.example.csv) (o importador espera ao menos uma coluna de data/hora e colunas de tokens).
6. **Sessões no OpenCode:**
   - Se você usa modelos DeepSeek pelo OpenCode e deseja incluí-los no contador, ative **Incluir sessões do OpenCode** em Configurações.

---

## 6. Erros na inicialização do aplicativo

### O aplicativo não abre no Windows 10
- Confirme se o **Microsoft Edge WebView2 Runtime** está instalado.

### "Iniciar com o Windows" não funciona após mover o executável
- Se você usou o executável portátil (`ai-usage-monitor.exe`) e depois moveu o arquivo para outra pasta, o caminho salvo no registro fica desatualizado.
- Abra **Configurações**, desative **Iniciar com o Windows** e ative novamente para atualizar o caminho em `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`.

### Banco SQLite corrompido ou bloqueado
- Garanta que não há outra instância do aplicativo aberta (verifique no Gerenciador de Tarefas por `ai-usage-monitor.exe`).
- Como último recurso (isso apaga histórico e configurações locais), encerre o processo e renomeie `%LOCALAPPDATA%\AIUsageMonitor\usage.db` para que o aplicativo crie um banco limpo na próxima abertura.

---

## 7. Problemas com a bandeja do Windows

### Não vejo o ícone na bandeja
- No Windows 10/11, ícones novos podem ficar recolhidos na seta **Mostrar ícones ocultos** (`^`) ao lado do relógio.
- Clique na seta `^` e arraste o ícone monocromático do **AI Usage Monitor** para a barra principal, ou fixe-o em *Configurações do Windows → Personalização → Barra de tarefas → Outros ícones da bandeja do sistema*.

### Fechei o popup mas o aplicativo continua rodando
- Este é o comportamento esperado para manter o monitoramento e o proxy DeepSeek ativos em segundo plano.
- Para encerrar completamente, clique com o botão direito no ícone da bandeja e selecione **Sair**, ou clique em **Encerrar AI Usage Monitor completamente** no final da tela de Configurações.
