# Contribuindo com o AI Usage Monitor

Obrigado pelo interesse em contribuir com o **AI Usage Monitor**! Este guia explica como reportar problemas, sugerir melhorias e enviar código mantendo o padrão visual, técnico e de privacidade do projeto.

---

## Como contribuir

### Reportar bugs
Antes de abrir uma nova Issue, verifique se o problema já não foi relatado. Ao reportar um bug usando o modelo de [Bug Report](.github/ISSUE_TEMPLATE/bug_report.md), inclua:
- Versão do Windows (ex.: Windows 11 24H2) e do AI Usage Monitor.
- Qual provedor ou funcionalidade apresentou o problema.
- Mensagem exibida em **Configurações → Estado das integrações**.
- Passos objetivos para reproduzir o comportamento.

> **Importante:** nunca cole tokens, chaves de API (`sk-...`), cookies, arquivos `auth.json` / `.credentials.json` ou dados pessoais em Issues ou Pull Requests.

### Sugerir funcionalidades
Use o modelo de [Feature Request](.github/ISSUE_TEMPLATE/feature_request.md) descrevendo:
- Qual problema real a funcionalidade resolve.
- Se a fonte de dados depende de API oficial, sessão local ou proxy.
- Impacto na simplicidade da interface (o aplicativo prioriza um painel compacto e minimalista).

### Enviar código (Pull Requests)
1. Faça um fork do repositório e crie uma branch descritiva a partir da branch principal:
   ```powershell
   git checkout -b fix/ajuste-reset-claude
   ```
2. Configure o ambiente seguindo [`docs/DEVELOPMENT.md`](docs/DEVELOPMENT.md).
3. Mantenha o escopo do PR focado em uma única correção ou melhoria.
4. Execute as verificações obrigatórias antes de abrir o PR:
   ```powershell
   npm run build
   cd src-tauri
   cargo test
   ```
5. Preencha o template de Pull Request explicando o que mudou, por quê e como foi validado.

---

## Diretrizes de código e design

### Identidade visual
- **Paleta estritamente monocromática:** use exclusivamente os tokens CSS definidos em `src/styles.css` (preto, branco e cinzas neutros). Não adicione cores vibrantes, gradientes coloridos ou cores distintas por provedor.
- **Compatibilidade com ambos os temas:** toda mudança na interface precisa ser verificada no **Modo Claro** e no **Modo Escuro**, garantindo contraste, alinhamento e legibilidade na janela compacta (`428 × 668` px e tamanho mínimo `376 × 500` px).
- **Honestidade dos dados:** se um provedor não retornar uma métrica, exiba `"Não disponível"` (ou estado de indisponibilidade). Nunca preencha com `0%` nem simule dados.

### Backend Rust e integrações
- Mantenha cada provedor isolado em seu próprio módulo dentro de `src-tauri/src/providers/`.
- Documente no cabeçalho do módulo se o endpoint utilizado é oficial ou interno e quais são suas limitações.
- Nunca bloqueie a interface: todas as chamadas HTTP e tarefas periódicas devem rodar de forma assíncrona via `tokio`.
- Nunca armazene credenciais em texto aberto; utilize o módulo `src-tauri/src/secrets.rs` (Windows DPAPI).
- Evite dependências desnecessárias e mantenha o aplicativo enxuto em memória e CPU.

### Documentação
- Se você adicionar um provedor, mudar um endpoint, criar uma configuração ou alterar comandos de build, atualize os arquivos correspondentes em `docs/` e no `README.md` no mesmo Pull Request.

---

## Adicionando um novo provedor

Consulte o passo a passo técnico na seção **Como adicionar um novo provedor** em [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md).
