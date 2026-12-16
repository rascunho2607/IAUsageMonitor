# Desenvolvimento e Compilação — AI Usage Monitor

Este guia reúne tudo o que você precisa para configurar o ambiente local no Windows, rodar o aplicativo em desenvolvimento, executar os testes e gerar builds de produção e instaladores.

---

## Stack e dependências principais

### Frontend (`package.json`)
- **React** `19.1.0` + **TypeScript** `5.8.3` + **Vite** `6.3.5`
- **Tauri API / CLI** `@tauri-apps/api` `2.5.0` e `@tauri-apps/cli` `2.5.0`
- **Ícones e tipografia local:** `lucide-react` `0.511.0`, `@fontsource/inter` `5.2.5`

### Backend (`src-tauri/Cargo.toml`)
- **Tauri** `2` (features `tray-icon`, `image-png`)
- **Runtime assíncrono e HTTP:** `tokio` `1`, `reqwest` `0.12` (`rustls-tls`, `json`, `stream`), `axum` `0.8`, `futures-util` `0.3`, `bytes` `1`
- **Banco e dados:** `rusqlite` `0.34` (`bundled` — compila SQLite embutido, sem DLL externa), `serde` / `serde_json` `1`, `chrono` `0.4`, `sha2` `0.10`, `hex` `0.4`, `dirs` `6`
- **Integração Windows (`cfg(windows)`):** `winreg` `0.55`, `windows-sys` `0.59` (`Win32_Foundation`, `Win32_Security_Cryptography`)

---

## Pré-requisitos do ambiente (Windows)

1. **Node.js e npm** (ambiente de referência: Node.js v24 / npm 11; versões LTS recentes compatíveis com Vite 6 também funcionam).
2. **Rust toolchain** via `rustup` com target `x86_64-pc-windows-msvc`:
   ```powershell
   rustup target list --installed
   ```
3. **Microsoft Visual Studio Build Tools** com carga de trabalho **Desenvolvimento para desktop com C++** (fornece `link.exe` e SDK do Windows exigidos pelo Cargo).
4. **Microsoft Edge WebView2 Runtime** (nativo no Windows 11).

---

## Configuração inicial

Clone o repositório e instale as dependências do frontend:

```powershell
npm install
```

As dependências Rust (`Cargo.toml`) são baixadas e compiladas automaticamente na primeira execução do `cargo` ou `tauri`.

---

## Scripts disponíveis (`package.json`)

| Comando | O que executa | Uso |
| :--- | :--- | :--- |
| `npm run dev` | `vite` (porta `1420`) | Inicia apenas o servidor Vite (usado internamente pelo Tauri em dev). |
| `npm run build` | `tsc && vite build` | Verifica tipagem TypeScript estrita e gera o bundle estático em `dist/`. |
| `npm run preview` | `vite preview` | Pré-visualiza o bundle de produção no navegador. |
| `npm run tauri dev` | `tauri dev` | Abre o aplicativo desktop nativo com hot reload do frontend e recompilação automática do Rust. |
| `npm run tauri build` | `tauri build` | Executa `npm run build`, compila o binário Rust otimizado (`release`) e gera instaladores Windows (MSI / NSIS). |
| `npm run tauri build -- --no-bundle` | `tauri build --no-bundle` | Compila apenas o executável standalone `src-tauri\target\release\ai-usage-monitor.exe` sem empacotar instaladores. |

---

## Executando testes

### Testes unitários do backend Rust
```powershell
cd src-tauri
cargo test
```

A suíte atual cobre:
- `db::tests::calendar_week_starts_sunday_midnight_local` — garante que a semana atual inicia exatamente no domingo `00:00:00` no fuso horário local.
- `db::tests::deepseek_period_and_deduplication_work` — valida fronteira semanal vs. janela móvel de 30 dias e deduplicação no SQLite.
- `proxy::tests::parses_deepseek_usage_and_deduplicates_response_id` — valida separação de `prompt_cache_hit_tokens` / `prompt_cache_miss_tokens` e deduplicação por `response_id`.
- `providers::deepseek::tests::csv_import_deduplicates_identical_rows` — valida importação CSV e descarte determinístico de duplicatas via SHA-256.
- `secrets::tests::dpapi_roundtrip` — valida criptografia e descriptografia real via Windows DPAPI.

### Verificação estrita do frontend
```powershell
npm run build
```

---

## Compilação de release e geração de instaladores

O perfil `[profile.release]` em `src-tauri/Cargo.toml` está configurado com `lto = true`, `codegen-units = 1`, `opt-level = "s"` e `strip = true`, gerando um binário enxuto (~10,6 MB).

### Executável standalone (portátil)
```powershell
npm run tauri build -- --no-bundle
```
Saída:
```text
src-tauri\target\release\ai-usage-monitor.exe
```

### Instaladores Windows (MSI e NSIS)
`src-tauri/tauri.conf.json` define `"bundle": { "active": true, "targets": "all" }`. Para gerar os instaladores:

```powershell
npm run tauri build
```
Saídas geradas em:
```text
src-tauri\target\release\bundle\msi\
src-tauri\target\release\bundle\nsis\
```

> **Nota sobre ícones:** os ícones monocromáticos do aplicativo e da bandeja ficam em `src-tauri/icons/` (`32x32.png`, `128x128.png`, `128x128@2x.png`, `icon.ico` e `tray.png`).
