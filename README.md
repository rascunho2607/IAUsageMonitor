# AI Usage Monitor

Painel desktop compacto para **Windows** que monitora, em uma única janela popup monocromática, o consumo real dos planos **ChatGPT Pro**, **Gemini AI Pro** e **Claude Pro**, além do consumo de tokens da **API DeepSeek**.

Construído com **Tauri v2 (Rust + WebView2)** e **React + TypeScript**, o aplicativo roda em segundo plano na bandeja do sistema com baixo consumo de memória (~33 MB de RAM), armazenamento local em SQLite e credenciais protegidas via Windows DPAPI.

> **[Baixar `ai-usage-monitor.exe` para Windows (64-bit)](https://github.com/rascunho2607/IAUsageMonitor/releases/latest/download/ai-usage-monitor.exe)** · [Página de Releases](https://github.com/rascunho2607/IAUsageMonitor/releases/latest)
>
> *Executável portátil standalone (~11 MB) — basta baixar, salvar em uma pasta fixa e abrir (não precisa compilar nem instalar dependências).*

---

## Sumário

- [Funcionalidades](#funcionalidades)
- [Capturas de tela](#capturas-de-tela)
- [Instalação](#instalação)
- [Primeiro uso](#primeiro-uso)
- [Como funciona o monitoramento](#como-funciona-o-monitoramento)
- [Privacidade e segurança](#privacidade-e-segurança)
- [Solução de problemas](#solução-de-problemas)
- [Desenvolvimento](#desenvolvimento)
- [Documentação complementar](#documentação-complementar)
- [Contribuição](#contribuição)
- [Licença](#licença)

---

## Funcionalidades

- **Monitoramento de assinaturas:**
  - **ChatGPT Pro** (e planos Plus/Team/Enterprise compatíveis com o endpoint): percentual utilizado, percentual restante, janela de 5 horas (exibida apenas quando retornada pelo plano), limite semanal e horário de reinicialização.
  - **Claude Pro** (e planos compatíveis): janela de 5 horas, limite semanal, percentual utilizado/restante, horário de reinicialização e detalhamento expansível (ex.: Claude Code vs. Chats).
  - **Gemini AI Pro**: janela de 5 horas, limite semanal, percentual utilizado/restante, horário de reinicialização e detalhamento expansível por grupo/modelo via comando oficial **Antigravity CLI** (`agy usage --json`) ou fallback via **Gemini CLI** (`~/.gemini/oauth_creds.json`).
- **Monitoramento da API DeepSeek:**
  - **Semana atual**: semana de calendário no fuso horário local (domingo `00:00` até o momento atual).
  - **Últimos 30 dias**: janela móvel de 30 dias contados a partir do momento atual.
  - Detalhamento de tokens de **entrada**, **saída**, **cache**, **total** e separação por modelo, com formatação legível (`K` / `M`).
  - **Proxy HTTP local transparente** (`http://127.0.0.1:43118`) com suporte a streaming SSE e deduplicação automática de chamadas.
  - **Consulta de saldo oficial** (`/user/balance`) usando chave de API opcional criptografada com Windows DPAPI.
  - **Importação de CSV** exportado de `platform.deepseek.com` sem duplicação de registros e sincronização opcional (somente leitura) de sessões DeepSeek no OpenCode local.
- **Experiência desktop nativa no Windows:**
  - Ícone na bandeja do sistema (clique esquerdo abre/oculta o popup; fechar a janela mantém o monitoramento ativo em segundo plano).
  - Inicialização opcional com o Windows e opção de iniciar minimizado na bandeja.
  - Atualização automática assíncrona em segundo plano com intervalo configurável (1 a 15 minutos, padrão de 5 minutos).
  - **Temas Claro, Escuro e Automático** (acompanha a aparência do Windows em tempo real), com estética estritamente monocromática.
  - **Suporte a múltiplos idiomas:** **Português** (padrão), **English** e **Español**, com seleção inicial em inglês na primeira abertura e troca instantânea nas Configurações (incluindo o menu da bandeja do Windows).
  - **Mascote animado (opcional, desativado por padrão):** fantasminha branco monocromático com máquina de estados autônoma, ativável por chave nas Configurações nos modos **dentro da janela** ou **livre na área de trabalho** (janela transparente independente sem roubo de foco e compatível com múltiplos monitores).
  - Histórico local persistido em SQLite (mantém o último snapshot válido como *Cache* caso ocorra indisponibilidade temporária).
  - **Modo resumido microcompacto** (`Ctrl+M` ou botão no cabeçalho): reduz a janela em ~80% em área mantendo métricas essenciais e barras finas legíveis.
  - **Sempre visível** (opcional nas Configurações): mantém o painel sobreposto acima de outras janelas.
  - **Chaves individuais por provedor** nas Configurações: oculta provedores não utilizados (por padrão **ChatGPT Pro** e **Claude Pro** vêm habilitados; **Gemini AI Pro / Antigravity** e **DeepSeek API** podem ser ativados quando desejar) e pausa consultas em segundo plano dos provedores desativados.
  - **Exibição de limite consumido ou disponível**: opção em Configurações para destacar o percentual restante em vez do consumido (padrão: consumido).
  - Atalhos de teclado: `Ctrl+R` (atualizar), `Ctrl+M` (modo resumido), `Ctrl+,` (configurações), `Esc` (voltar/ocultar na bandeja).

---

## Capturas de tela

| Modo Escuro | Modo Claro |
| :---: | :---: |
| <img src="docs/screenshots/dashboard-dark.png" alt="Painel principal no modo escuro" width="340" /> | <img src="docs/screenshots/dashboard-light.png" alt="Painel principal no modo claro" width="340" /> |
| <img src="docs/screenshots/settings-dark.png" alt="Configurações no modo escuro" width="340" /> | <img src="docs/screenshots/settings-light.png" alt="Configurações no modo claro" width="340" /> |

<sub>Capturas da interface real com dados ilustrativos (veja [`docs/screenshots/README.md`](docs/screenshots/README.md)).</sub>

---

## Instalação

### Requisitos mínimos
- **Sistema operacional:** Windows 10 (64-bit) ou Windows 11 (64-bit).
- **WebView2 Runtime:** já presente nativamente no Windows 11 e na maioria das instalações atualizadas do Windows 10 (caso ausente, o instalador oficial da Microsoft é necessário).

### Opção 1: Versão pré-compilada (Releases — recomendado)

1. Baixe diretamente o executável portátil para Windows 64-bit:
   - **Download direto:** [`ai-usage-monitor.exe`](https://github.com/rascunho2607/IAUsageMonitor/releases/latest/download/ai-usage-monitor.exe)
   - **Todas as versões:** [GitHub Releases](https://github.com/rascunho2607/IAUsageMonitor/releases/latest)
2. Salve `ai-usage-monitor.exe` em uma pasta fixa (ex.: `C:\Ferramentas\AIUsageMonitor\`) — especialmente se pretende ativar **Iniciar com o Windows** — e execute com duplo clique.

### Opção 2: Compilar localmente a partir do código-fonte
Veja o passo a passo completo em [`docs/INSTALLATION.md`](docs/INSTALLATION.md) e [`docs/DEVELOPMENT.md`](docs/DEVELOPMENT.md).

---

## Primeiro uso

1. **Instale e abra o aplicativo** — o popup compacto aparecerá próximo à bandeja do Windows e o ícone do AI Usage Monitor ficará ativo na área de notificação.
2. **Verifique as sessões detectadas automaticamente** — se você já utiliza **Codex CLI** (`~/.codex/auth.json`) ou **Claude Code** (`~/.claude/.credentials.json`) no computador, **ChatGPT Pro** e **Claude Pro** começarão a exibir os dados reais imediatamente, sem precisar manter nenhum CLI ou editor aberto.
3. **Autentique o Gemini AI Pro (opcional)** — se o **Antigravity CLI** (`~/.gemini/bin/agy.exe` ou `agy` no `PATH`) já estiver instalado e autenticado, o consumo de 5h e semanal (equivalente ao *View Usage*) é detectado automaticamente. Como alternativa, execute `npx @google/gemini-cli` uma vez para gerar `~/.gemini/oauth_creds.json` e clique em atualizar (`Ctrl+R`).
4. **Configure a API DeepSeek (opcional)** — abra **Configurações** (`Ctrl+,`):
   - **Proxy local de captura:** já inicia ativo em `http://127.0.0.1:43118`. Aponte o `base_url` dos seus scripts ou clientes DeepSeek para esse endereço para contabilizar tokens automaticamente.
   - **Chave da API (opcional):** informe sua chave `sk-...` para consultar o saldo oficial (`/user/balance`). Ela é criptografada localmente via Windows DPAPI.
   - **Importar CSV (opcional):** importe o histórico exportado de `platform.deepseek.com` para compor os períodos anteriores.
5. **Confira o estado das integrações** — na seção **Estado das integrações** em Configurações, confirme se cada provedor está conectado ou veja diagnósticos detalhados de erro.
6. **Consulte o painel de consumo** — clique em qualquer seta (`⌄`) nos cards para expandir detalhamentos (modelos, divisões de uso ou URL do proxy); no DeepSeek, alterne entre **Semana atual** e **Últimos 30 dias**.
7. **Ajuste suas preferências** — defina **Tema** (`Claro`, `Escuro` ou `Automático`), **Atualização automática** e intervalo, **Iniciar com o Windows** e **Iniciar minimizado na bandeja**.

Guia detalhado em [`docs/CONFIGURATION.md`](docs/CONFIGURATION.md).

---

## Como funciona o monitoramento

Cada provedor utiliza o mecanismo mais confiável disponível hoje, sem scraping de interface web e sem pedir senhas diretamente:

| Provedor | Origem dos dados | Tipo de integração | Principais limitações conhecidas |
| :--- | :--- | :--- | :--- |
| **ChatGPT Pro** | Sessão OAuth local (`~/.codex/auth.json`) → `chatgpt.com/backend-api/wham/usage` | Endpoint interno autenticado por sessão local | Endpoint interno sujeito a alterações da OpenAI; exige login prévio no Codex CLI. |
| **Claude Pro** | Sessão OAuth local (`~/.claude/.credentials.json`) → `api.anthropic.com/api/oauth/usage` | Endpoint OAuth interno | Possui *rate limit* rigoroso (`HTTP 429`); recomenda-se intervalo `>= 5 min`. Quando o token expira, é necessário reautenticar via `claude login`. |
| **Gemini AI Pro** | **Antigravity CLI** (`agy usage --json`) ou fallback **Gemini CLI** (`~/.gemini/oauth_creds.json` → `cloudcode-pa.googleapis.com`) | Comando oficial local (Antigravity CLI) / API interna (Gemini CLI) | Requer login prévio no Antigravity ou Gemini CLI; no fallback Gemini CLI o limite semanal pode não ser exposto. |
| **DeepSeek API** | Saldo oficial (`api.deepseek.com/user/balance`) + Proxy local / CSV / OpenCode + SQLite | API oficial (saldo) + Coleta e cálculo local (tokens) | A DeepSeek **não disponibiliza endpoint oficial de histórico de tokens**. Somente chamadas capturadas pelo proxy local, importadas via CSV ou sincronizadas do OpenCode (se ativado) são contabilizadas. |

Quando um provedor não retorna uma métrica específica ou está indisponível, o aplicativo exibe `"Não disponível"` ou o estado real do erro — nunca exibe `0%` como se fosse um consumo confirmado.

Detalhes técnicos completos de endpoints, refresh de tokens, janelas de cálculo e deduplicação em [`docs/INTEGRATIONS.md`](docs/INTEGRATIONS.md).

---

## Privacidade e segurança

- **Zero telemetria e zero servidores próprios:** o aplicativo não possui backend próprio, não coleta analytics e não envia dados para terceiros. Toda comunicação de rede ocorre diretamente entre o seu computador e os endpoints dos provedores configurados.
- **Armazenamento 100% local:** configurações, snapshots e histórico de tokens ficam salvos em SQLite em `%LOCALAPPDATA%\AIUsageMonitor\usage.db`.
- **Credenciais protegidas:**
  - Sessões existentes (`auth.json`, `.credentials.json`, `oauth_creds.json`) são lidas apenas em modo leitura para consulta de uso; o aplicativo nunca pede sua senha.
  - A chave da API DeepSeek (opcional) é criptografada com **Windows DPAPI** (`CryptProtectData`), vinculada exclusivamente ao seu usuário do Windows — nunca gravada em texto aberto.
- **Como apagar todos os dados locais:** feche completamente o aplicativo (bandeja → **Sair**), desative **Iniciar com o Windows** (se habilitado) e exclua a pasta `%LOCALAPPDATA%\AIUsageMonitor\`.

Documentação completa em [`docs/PRIVACY.md`](docs/PRIVACY.md).

---

## Solução de problemas

| Problema | Causa provável e solução rápida |
| :--- | :--- |
| **Sessão expirada (ChatGPT / Claude / Gemini)** | O token OAuth local expirou. Reautentique no CLI correspondente (`codex login`, `claude login` ou `npx @google/gemini-cli`) e clique em atualizar. |
| **Claude exibindo *Cache* ou HTTP 429** | O endpoint `/api/oauth/usage` limita consultas frequentes. Mantenha o intervalo de atualização em **5 minutos ou mais**; o último dado válido é preservado automaticamente. |
| **DeepSeek zerado / sem registros** | A API DeepSeek não retorna histórico retroativo. Confirme se o **Proxy local** está ativo e aponte o `base_url` dos seus clientes para `http://127.0.0.1:43118`, ou importe um CSV do console DeepSeek. |
| **Fechei a janela mas o app continua aberto** | Comportamento intencional: fechar o popup oculta o aplicativo na bandeja do Windows. Para encerrar completamente, clique com o botão direito no ícone da bandeja → **Sair**. |
| **Erro ao iniciar o proxy na porta 43118** | Outra aplicação já está usando a porta `43118`. Encerre o processo conflitante ou ajuste `deepseekProxyPort` nas configurações armazenadas. |

Veja todos os cenários e passos de diagnóstico em [`docs/TROUBLESHOOTING.md`](docs/TROUBLESHOOTING.md).

---

## Desenvolvimento

### Pré-requisitos
- **Node.js** (testado com v24) e **npm**
- **Rust** (`rustup` com target `x86_64-pc-windows-msvc`)
- **Visual Studio Build Tools / C++ MSVC** (linker do Windows)
- **WebView2 Runtime**

### Comandos reais do projeto

```powershell
# 1. Instalar dependências do frontend
npm install

# 2. Executar em modo de desenvolvimento (Vite + Tauri com hot reload)
npm run tauri dev

# 3. Executar testes unitários do backend Rust
cd src-tauri
cargo test
cd ..

# 4. Validar TypeScript e gerar bundle do frontend
npm run build

# 5. Compilar executável standalone de release (sem empacotar instalador)
npm run tauri build -- --no-bundle

# 6. Compilar executável e gerar instaladores Windows (MSI / NSIS)
npm run tauri build
```

Guia completo de arquitetura e desenvolvimento em [`docs/DEVELOPMENT.md`](docs/DEVELOPMENT.md) e [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md).

---

## Documentação complementar

| Documento | Conteúdo |
| :--- | :--- |
| [`docs/INSTALLATION.md`](docs/INSTALLATION.md) | Requisitos, instalação no Windows e verificação inicial |
| [`docs/CONFIGURATION.md`](docs/CONFIGURATION.md) | Configuração de cada provedor, proxy DeepSeek, CSV e preferências |
| [`docs/INTEGRATIONS.md`](docs/INTEGRATIONS.md) | Endpoints, autenticação, cálculos de período, deduplicação e limitações |
| [`docs/PRIVACY.md`](docs/PRIVACY.md) | Armazenamento local, DPAPI, conexões externas e remoção de dados |
| [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) | Arquitetura Tauri/React, IPC, SQLite, proxy e como adicionar provedores |
| [`docs/DEVELOPMENT.md`](docs/DEVELOPMENT.md) | Ambiente de desenvolvimento, testes, build e geração de instaladores |
| [`docs/TROUBLESHOOTING.md`](docs/TROUBLESHOOTING.md) | Diagnóstico e solução dos problemas mais comuns |
| [`CONTRIBUTING.md`](CONTRIBUTING.md) | Diretrizes para reportar bugs, sugerir melhorias e abrir Pull Requests |

---

## Contribuição

Contribuições da comunidade são bem-vindas! Você pode ajudar reportando problemas, sugerindo melhorias, aprimorando integrações ou corrigindo bugs.

Leia [`CONTRIBUTING.md`](CONTRIBUTING.md) antes de abrir uma Issue ou Pull Request.

---

## Licença

**Pendente de definição pelo mantenedor do projeto.**

Nenhuma licença open source foi definida ou concedida ainda neste repositório. Até que um arquivo `LICENSE` oficial seja adicionado pelo responsável pelo projeto, todos os direitos permanecem reservados ao autor.
