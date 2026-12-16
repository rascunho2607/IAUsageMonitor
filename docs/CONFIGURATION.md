# Configuração — AI Usage Monitor

Este guia explica como conectar cada provedor, configurar o monitoramento local da API DeepSeek e ajustar o comportamento do aplicativo no Windows.

Para abrir as configurações, clique no ícone de engrenagem no topo da janela ou pressione `Ctrl+,`.

---

## 1. ChatGPT Pro

O AI Usage Monitor consulta automaticamente a sessão OAuth salva localmente pelo **Codex CLI**.

### Caminho padrão monitorado
```text
%USERPROFILE%\.codex\auth.json
```

### Como autenticar
1. Se ainda não estiver autenticado, faça login no Codex CLI:
   ```powershell
   codex login
   ```
2. Após concluir o login no navegador, o arquivo `~/.codex/auth.json` será criado.
3. No AI Usage Monitor, clique em atualizar (`Ctrl+R`). Não é necessário manter o Codex CLI aberto após o login.

### Caminho personalizado
Se o seu arquivo `auth.json` estiver em outro local:
1. Abra **Configurações → Estado das integrações**.
2. Clique em **Caminhos**.
3. Preencha o campo `ChatGPT: ~/.codex/auth.json` com o caminho completo e clique fora do campo para salvar.

---

## 2. Claude Pro

O AI Usage Monitor consulta automaticamente a sessão OAuth salva localmente pelo **Claude Code**.

### Caminho padrão monitorado
```text
%USERPROFILE%\.claude\.credentials.json
```

### Como autenticar
1. Se ainda não estiver autenticado, execute:
   ```powershell
   claude login
   ```
2. Conclua a autenticação na conta Claude Pro.
3. Clique em atualizar (`Ctrl+R`) no AI Usage Monitor. Não é necessário manter o Claude Code ou o VS Code abertos.

### Caminho personalizado
Em **Configurações → Estado das integrações → Caminhos**, informe o caminho completo no campo `Claude: ~/.claude/.credentials.json`.

> **Recomendação de intervalo:** o endpoint de uso do Claude aplica limite de taxa (`HTTP 429`). Mantenha o intervalo de atualização automática em **5 minutos ou mais**.

---

## 3. Gemini AI Pro

O AI Usage Monitor suporta dois métodos oficiais/locais para o **Gemini AI Pro**, nesta ordem de prioridade:

### Método 1: Antigravity CLI (`agy usage --json`) — automático (recomendado)
Se o **Google Antigravity** / **Antigravity CLI** estiver instalado e autenticado, o monitor detecta automaticamente o executável em:
- `%USERPROFILE%\.gemini\bin\agy.exe`
- `%USERPROFILE%\.local\bin\agy.exe`
- `%LOCALAPPDATA%\Programs\Antigravity\agy.exe`
- Ou `agy` disponível no `PATH` do sistema

O aplicativo executa silenciosamente o comando oficial `agy usage --json` em segundo plano (sem abrir janela de terminal e sem precisar manter o Antigravity ou o VS Code abertos), exibindo exatamente as janelas de **5 horas** e **semanal** do painel *View Usage*, além do detalhamento por grupo de modelos.

### Método 2: Gemini CLI (`~/.gemini/oauth_creds.json`) — fallback
Caso o `agy` não esteja instalado:
1. Execute no PowerShell ou Terminal:
   ```powershell
   npx @google/gemini-cli
   ```
2. Faça login com sua conta Google associada ao plano **Gemini AI Pro**.
3. Assim que `%USERPROFILE%\.gemini\oauth_creds.json` for criado, feche o CLI e clique em atualizar (`Ctrl+R`).

### Caminho personalizado
Em **Configurações → Estado das integrações → Caminhos**, informe o caminho completo para `agy.exe` (terminando em `.exe`) ou para o arquivo `oauth_creds.json`.

---

## 4. DeepSeek API

A API oficial da DeepSeek **não disponibiliza endpoint para histórico de tokens por período** (apenas consulta de saldo). Por isso, o aplicativo oferece três mecanismos complementares e transparentes:

### A. Proxy local transparente (recomendado para contabilizar tokens reais)
O proxy inicia ativado por padrão em:
```text
http://127.0.0.1:43118
```

Ele encaminha todas as requisições para `https://api.deepseek.com` preservando seus cabeçalhos de autorização e *streaming* SSE em tempo real, registrando no SQLite local o objeto oficial `usage` retornado pela API.

**Como usar nos seus clientes/scripts:**
- Configure o `base_url` do seu SDK OpenAI/DeepSeek para `http://127.0.0.1:43118` (ou `http://127.0.0.1:43118/v1`).
- Em chamadas com `stream=True`, inclua `stream_options={"include_usage": True}` para que a API DeepSeek envie o bloco final `usage` no stream.
- Veja um exemplo pronto sem credenciais reais em [`examples/deepseek-proxy-client.example.py`](examples/deepseek-proxy-client.example.py).

> **Transparência:** o contador de tokens da Semana atual e dos Últimos 30 dias contabiliza **apenas** chamadas capturadas pelo proxy local, importadas via CSV ou sincronizadas do OpenCode (caso ativado). Chamadas feitas diretamente a `api.deepseek.com` fora do proxy não aparecem automaticamente.

### B. Chave da API DeepSeek (opcional — saldo oficial)
1. Em **Configurações → DeepSeek API**, cole sua chave (`sk-...`) no campo **Chave da API**.
2. Clique em **Salvar**.
3. A chave é criptografada imediatamente com **Windows DPAPI** antes de ser gravada no SQLite e é usada exclusivamente para consultar `GET https://api.deepseek.com/user/balance`.
4. Para remover a chave salva, clique no ícone de lixeira ao lado do campo.

### C. Importação de CSV histórico (opcional)
Para trazer consumo e custo anteriores diretamente do console oficial da DeepSeek:
1. Acesse `platform.deepseek.com`, vá até a seção de uso/faturamento e exporte os arquivos `.csv` (a plataforma gera `amount-<início>_<fim>.csv` com tokens/requisições e `cost-<início>_<fim>.csv` com custos diários).
2. No AI Usage Monitor, abra **Configurações → DeepSeek API → Importar histórico CSV** e clique em **CSV**.
3. Você pode selecionar **ambos os arquivos de uma só vez** (`amount-*.csv` e `cost-*.csv`). O aplicativo agrega múltiplas faixas de preço do mesmo dia, soma `request_count`, atualiza dias parciais quando reexportados e ignora duplicatas automaticamente.
4. Também continua aceitando CSVs genéricos no formato de [`examples/deepseek-usage.example.csv`](examples/deepseek-usage.example.csv).

### D. Incluir sessões locais do OpenCode (opcional)
Se você utiliza o **OpenCode** localmente com modelos DeepSeek:
- Ative **Incluir sessões do OpenCode** em **Configurações → DeepSeek API**.
- O aplicativo lê `%USERPROFILE%\.local\share\opencode\opencode.db` em modo estritamente **somente leitura**, importando mensagens de modelos que contenham `deepseek`, sem duplicar registros.
- Esta opção vem **desativada por padrão** para evitar misturar sessões locais gratuitas ou de terceiros com o consumo direto da API DeepSeek sem sua escolha explícita.

---

## 5. Preferências do aplicativo

| Opção | Descrição | Valor padrão |
| :--- | :--- | :--- |
| **Idioma** | `Português`, `English` ou `Español` (atualiza interface, formatação de números/datas e menu da bandeja). Na primeira abertura do aplicativo, um popup em inglês permite escolher o idioma inicial. | `Português` |
| **Tema da interface** | `Claro`, `Escuro` ou `Automático` (acompanha o Windows). Também pode ser alternado rapidamente pelo botão no cabeçalho. | `Automático` |
| **Modo resumido** | Reduz a janela para o layout microcompacto (~80% menor, `246px` de largura) com resumo essencial. Também acessível pelo botão no cabeçalho ou `Ctrl+M`. | Desativado |
| **Exibir limite disponível** | Quando ativada, destaca o percentual restante/disponível (e preenche a barra com o saldo restante) em vez do percentual consumido. | Desativado (exibe consumido) |
| **Provedores exibidos** | Chaves individuais para habilitar/ocultar ChatGPT Pro, Claude Pro, Gemini AI Pro (Antigravity) e DeepSeek API. Provedores desativados não fazem consultas em segundo plano nem mantêm o proxy DeepSeek ativo. | ChatGPT Pro e Claude Pro ativados; Gemini/Antigravity e DeepSeek desativados |
| **Atualização automática** | Consulta os provedores periodicamente em segundo plano. | Ativado |
| **Intervalo** | `1 min`, `2 min`, `5 min`, `10 min` ou `15 min`. | `5 min` |
| **Iniciar com o Windows** | Cria/remove a entrada `AIUsageMonitor` em `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` com a flag `--autostart`. | Desativado |
| **Iniciar minimizado na bandeja** | Ao abrir manualmente, inicia oculto na bandeja sem exibir o popup. | Desativado |
| **Sempre visível** | Mantém a janela sempre sobreposta acima de outros aplicativos (`always-on-top`). | Desativado |
| **Mascote** | Chave para habilitar/desabilitar o fantasminha animado e, quando ativo, escolher modo (`Na janela` ou `Área de trabalho`), velocidade (`Lenta`, `Normal`, `Rápida`), tamanho (`Pequeno`, `Médio`, `Grande`), pausa de movimentação e reações. | Desativado |
| **Proxy local de captura** | Liga ou desliga o servidor HTTP local do DeepSeek (`127.0.0.1:43118`). | Ativado |

> **Nota sobre a porta do proxy:** a porta padrão é `43118` (`deepseekProxyPort` na tabela `settings` do SQLite). O backend suporta qualquer porta `>= 1024`, embora o campo de edição de porta ainda não esteja exposto diretamente na interface de Configurações.

---

## 6. Conferindo o estado das integrações

Na seção **Estado das integrações** em Configurações, cada um dos quatro provedores exibe:
- **Status atual:** `Conectado`, `Captura local`, `Sessão expirada`, `Não configurado`, `Indisponível` ou `Erro`.
- **Detecção de sessão local:** se o arquivo de credenciais ou proxy foi encontrado.
- **Última sincronização** e eventual **mensagem de diagnóstico** retornada pelo endpoint.
