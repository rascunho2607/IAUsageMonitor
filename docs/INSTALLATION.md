# Instalação — AI Usage Monitor

Este guia detalha os requisitos mínimos, formas de instalação no Windows e validação após a primeira execução.

---

## Requisitos do sistema

| Item | Requisito |
| :--- | :--- |
| **Sistema operacional** | Windows 10 (64-bit, versão 1903+) ou Windows 11 (64-bit) |
| **Arquitetura** | `x86_64` (64 bits) |
| **Runtime de interface** | Microsoft Edge WebView2 Runtime (já pré-instalado no Windows 11 e na maioria dos sistemas Windows 10 atualizados) |
| **Espaço em disco** | ~15 MB para o executável + poucos MB para o banco SQLite local |
| **Permissões** | Usuário padrão (não requer privilégios de administrador) |

> **Observação de plataforma:** o AI Usage Monitor foi construído especificamente para **Windows** (utiliza Windows DPAPI, registro `HKCU\...\Run`, tema do sistema via registro e bandeja do Windows). macOS e Linux não são suportados atualmente.

---

## Opção 1: Instalação via Release oficial (recomendado para usuários)

- **Download direto do executável portátil:** [`ai-usage-monitor.exe`](https://github.com/rascunho2607/IAUsageMonitor/releases/latest/download/ai-usage-monitor.exe)
- **Página de versões:** [GitHub Releases](https://github.com/rascunho2607/IAUsageMonitor/releases/latest)

### Usando o executável portátil (`ai-usage-monitor.exe`)
1. Baixe [`ai-usage-monitor.exe`](https://github.com/rascunho2607/IAUsageMonitor/releases/latest/download/ai-usage-monitor.exe).
2. Mova o arquivo para uma pasta permanente de sua preferência (por exemplo, `C:\Users\<seu-usuario>\Apps\AIUsageMonitor\ai-usage-monitor.exe`).
   > **Dica:** se você pretende ativar **Iniciar com o Windows**, evite executar o binário diretamente da pasta `Downloads`, pois o registro do Windows apontará para o caminho atual do executável.
3. Execute `ai-usage-monitor.exe` com duplo clique.

### Usando o instalador (`.msi` ou `-setup.exe`, quando disponível na Release)
1. Baixe o instalador correspondente à versão mais recente (`AI Usage Monitor_<versão>_x64_en-US.msi` ou `AI Usage Monitor_<versão>_x64-setup.exe`).
2. Execute o instalador e siga as etapas do assistente.
3. Abra o **AI Usage Monitor** pelo Menu Iniciar.

---

## Opção 2: Compilar localmente a partir do código-fonte

Caso ainda não haja um binário pré-compilado publicado ou você prefira compilar por conta própria:

1. Instale os pré-requisitos listados em [`DEVELOPMENT.md`](DEVELOPMENT.md) (Node.js, Rust MSVC e Visual Studio Build Tools).
2. No diretório do projeto, execute:
   ```powershell
   npm install
   npm run tauri build -- --no-bundle
   ```
3. O executável standalone será gerado em:
   ```text
   src-tauri\target\release\ai-usage-monitor.exe
   ```
4. Para gerar também os instaladores Windows (`.msi` e NSIS `-setup.exe`), execute:
   ```powershell
   npm run tauri build
   ```
   Os instaladores serão criados em `src-tauri\target\release\bundle\`.

---

## Dependência: Microsoft Edge WebView2

O aplicativo usa o **WebView2** nativo do Windows para renderizar a interface sem embutir um navegador Chromium completo (mantendo o consumo de RAM baixo).

Se o aplicativo não abrir em uma instalação antiga do Windows 10, instale o **Evergreen Bootstrapper** oficial da Microsoft (Microsoft Edge WebView2 Runtime) e execute o aplicativo novamente.

---

## Parâmetros opcionais de linha de comando

O executável aceita argumentos opcionais para inicialização silenciosa:

| Flag | Comportamento |
| :--- | :--- |
| `--minimized` | Inicia o aplicativo oculto diretamente na bandeja do Windows, mantendo o monitoramento e o proxy local ativos. |
| `--autostart` | Mesmo efeito de `--minimized`; usado automaticamente na entrada gravada ao ativar **Iniciar com o Windows**. |

---

## Verificando se a instalação funcionou

Ao abrir o aplicativo:
1. O popup compacto (**AI Usage Monitor**) deve aparecer próximo ao canto inferior direito, acima da barra de tarefas.
2. O ícone monocromático do aplicativo deve surgir na área de notificação (bandeja do Windows).
3. O banco de dados local será criado automaticamente em:
   ```text
   %LOCALAPPDATA%\AIUsageMonitor\usage.db
   ```
4. Se o proxy DeepSeek estiver ativado (padrão), a porta local `127.0.0.1:43118` ficará ativa imediatamente.

Próximo passo: siga [`CONFIGURATION.md`](CONFIGURATION.md) para conectar seus provedores.
