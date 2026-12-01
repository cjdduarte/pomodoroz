<h1 align="center">Pomodoroz</h1>

<h3 align="center">Foco flexível. Pausa inteligente. Progresso real.</h3>

<p align="center"><em>Timer de foco adaptável — 25/5 é ponto de partida, não regra.</em></p>

<p align="center">
  <a href="README.md">English version</a>
</p>

<p align="center">
  <a href="https://github.com/cjdduarte/pomodoroz/releases/latest"><img alt="release" src="https://img.shields.io/github/v/release/cjdduarte/pomodoroz?label=release&color=blue"></a>
  <a href="https://github.com/cjdduarte/pomodoroz/releases"><img alt="downloads" src="https://img.shields.io/github/downloads/cjdduarte/pomodoroz/total?label=downloads&color=green"></a>
  <a href="LICENSE"><img alt="license" src="https://img.shields.io/github/license/cjdduarte/pomodoroz?label=license&color=yellow"></a>
</p>

<p align="center">
  <img src="assets/timerA.png" alt="Pomodoroz - Tema Claro" width="49%"><img src="assets/timerB.png" alt="Pomodoroz - Tema Escuro" width="49%">
</p>

<p align="center">
  <img src="assets/miniA.png" alt="Pomodoroz - Prévia Mini A" width="49%"><img src="assets/miniB.png" alt="Pomodoroz - Prévia Mini B" width="49%">
</p>

<p align="center">
  <img src="assets/gridA.png" alt="Pomodoroz - Prévia Grid A" width="49%"><img src="assets/gridB.png" alt="Pomodoroz - Prévia Grid B" width="49%">
</p>

<p align="center">
  <br>
  <a href="#-sobre">Sobre</a>
  .
  <a href="#-funcionalidades">Funcionalidades</a>
  .
  <a href="#-instalação">Instalação</a>
  .
  <a href="#-desenvolvimento">Desenvolvimento</a>
  .
  <a href="#-contribuindo">Contribuindo</a>
  .
  <a href="#-privacidade">Privacidade</a>
  .
  <a href="#-licença">Licença</a>
  <br>
  <br>
</p>

## 🔗 Sobre

**Pomodoroz** é um fork do [Pomatez](https://github.com/zidoro/pomatez) por [Roldan Montilla Jr](https://github.com/roldanjr), iniciado em 2026-03-25. Agradecimento ao autor original pela base sólida.

### Por que este fork existe?

O **Pomatez já permite configurar tempos livremente** (não é preso ao 25/5).  
O objetivo do Pomodoroz não é "corrigir flexibilidade", e sim adicionar recursos de fluxo para fricções comuns na rotina: iniciar tarefas, decidir o próximo passo, manter noção de tempo e fazer pausas de verdade.

### Pomatez vs Pomodoroz (visão rápida)

| Área                            | Pomatez (original)                                                                             | Pomodoroz (este fork)                                                                           |
| ------------------------------- | ---------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------- |
| Arquitetura de runtime          | Workspace misto (`app/electron` + `app/tauri`) com scripts legados de Electron ainda presentes | Runtime Tauri-only com `src-tauri/` dedicado e sem caminho de execução Electron                 |
| Base de frontend                | React 16                                                                                       | React 19                                                                                        |
| Gerenciador de pacotes          | Yarn (histórico)                                                                               | pnpm                                                                                            |
| Base Tauri                      | Tauri 2 (alpha)                                                                                | Tauri `2.12.x`, com capabilities explícitas e plugins pinados                                   |
| Estatísticas                    | Não                                                                                            | Sim (relatório por período, progresso de longo prazo, detalhamentos e limpeza de histórico)     |
| Visualização em grade (grid)    | Não                                                                                            | Sim (**Grade de Rotação de Estudos** com ciclo diário, Sortear e clique direito para Timer)     |
| Rodapé da grade (status atual)  | Não                                                                                            | Sim (contadores de total, visitadas e restantes)                                                |
| Prioridades de tarefas          | Não                                                                                            | Sim (estrela na Lista/Grade, seção de prioridades e opção de Sortear priorizadas)               |
| Importação/Exportação de listas | Não                                                                                            | Sim (**importação/exportação JSON de listas/cartões** com validação e modos merge/substituição) |
| Extensão de foco                | Não                                                                                            | Sim (extensão curta/longa opcional com durações configuráveis e aviso no tray)                  |
| Pausas de 0 minuto              | Não                                                                                            | Sim (pula pausas quando a duração da pausa curta/longa é definida como zero)                    |
| Contagem de ociosidade          | Não                                                                                            | Sim (tempo ocioso por período + opção de mover foco para Ocioso no reset)                       |
| Idiomas suportados              | 4                                                                                              | 7 suportados                                                                                    |

> Data da comparação: 2026-05-18.

### Começo rápido (sugestões)

- **Só começa** — 5 min foco / 1 min pausa
- **Sprint** — 10 min foco / 3 min pausa
- **Clássico** — 25 min foco / 5 min pausa
- **Flow** — 50 min foco / 10 min pausa

### O que este fork adiciona sobre o Pomatez

**Paralisia de início**

- **Grade de Rotação de Estudos** com status diário por cartão.
- **Botão Sortear** para escolher a próxima tarefa quando você trava no "por onde começo?".
- **Prioridades de tarefas** para marcar cartões importantes pela Lista ou Grade, mostrar prioridades pendentes primeiro e opcionalmente limitar o Sorteio a tarefas priorizadas.

**Noção de tempo**

- **Notificações progressivas** (60s e 30s antes das transições).
- **Assistente de voz** com aviso sonoro de status da sessão.
- **Extensão de foco** perto do fim de um bloco de foco, com uma escolha curta/longa por sessão.

**Qualidade de pausa**

- **Tela cheia nas pausas** para reduzir distrações e incentivar descanso.
- **Pausas de 0 minuto** (auto-skip) quando você quer manter o ritmo.

**Estrutura em dias difíceis**

- **Modo rigoroso** (sem pausar/pular/resetar após iniciar).
- **Voltar pode contar como Ocioso** para registrar reset de foco de forma honesta.

**Visibilidade de progresso**

- **Módulo de Estatísticas** com relatório por período separado do progresso de longo prazo.
- **Métricas por período** para foco, pausa, ocioso, ciclos completos, principais focos e fluxo diário.
- **Visão de progresso** com sequência, nível/XP, meta de hoje, marcos, heatmap de 30 dias e barras dos últimos 7 dias.
- **Principais focos por tarefa**: as 5 combinações lista/tarefa com mais tempo de foco no período, com ciclos completos.

**Qualidade de vida**

- **Importação/Exportação de listas e tarefas** em JSON (validação + merge/substituição).
- **Modo compacto aprimorado** com grade expansível e menu de ações.
- **Som de notificação customizável**.
- **Seleção de tarefa por clique direito** com integração ao Timer.

> **Nota:** Pomodoroz é uma ferramenta de produtividade, não orientação médica. Se você tem um diagnóstico de TDAH ou suspeita, procure acompanhamento profissional.

### Evidências e histórico

- Entregas implementadas: [CHANGELOG.pt.md](CHANGELOG.pt.md)
- Roadmap de melhorias pendentes: [docs/IMPROVEMENTS.md](docs/IMPROVEMENTS.md)
- Referência de encerramento da migração: [docs/MIGRATION_TO_TAURI.md](docs/MIGRATION_TO_TAURI.md)

## ✨ Funcionalidades

### Timer

- Modos: **Foco**, **Pausa curta**, **Pausa longa** e **Pausas especiais** (horários configuráveis).
- Controles: iniciar, pausar, pular, resetar.
- Rodadas de sessão configuráveis.
- **Extensão de foco** — prompt opcional `+curto` / `+longo` perto do fim do foco, com durações configuráveis.
- **Modo rigoroso** — impede pausar/pular/resetar uma vez iniciado.
- **Início automático** do foco após a pausa.
- **Breaks de 0 minutos** — pula a pausa automaticamente.
- **Animação de progresso** (desativável).

### Tarefas

- Criar listas e tarefas com descrição.
- Arrastar e soltar para reordenar (listas e cartões).
- Mover cartões priorizados para o topo pelo menu de ações de cada lista.
- Marcar como concluído, pular ou excluir.
- **Prioridades de tarefas** — marcar/desmarcar cartões importantes pela Lista ou Grade; prioridades pendentes aparecem primeiro na Grade de Rotação de Estudos.
- **Desfazer/Refazer** (Ctrl+Z / Ctrl+Shift+Z).
- **Importação/Exportação** em JSON com validação, regeneração de IDs e opção merge ou substituição.

### Grade de Rotação de Estudos

- Alternância entre visualização em **lista** e **grade**.
- Status diário por cartão: branco → verde → vermelho.
- **Botão Sortear** — seleção aleatória por fase (branco→verde, depois verde→vermelho).
- **Seção e filtro de prioridades** — prioridades pendentes aparecem primeiro, e o Sorteio pode ser limitado a tarefas priorizadas.
- **Colunas**: Auto / 1 / 2 / 3 / 4 (preferência persistente).
- **Modo agrupado** — separadores por lista com toggle Agrupar/Desagrupar.
- **Reset de cores** com confirmação e reset automático diário.
- Clique direito seleciona a tarefa ativa e navega ao Timer.

### Estatísticas

- **Períodos**: Hoje, Semana (7d), Mês (30d), Tudo.
- **Relatório por período**: tempo de foco, pausa, ocioso, ciclos completos, principais focos e fluxo diário.
- **Progresso de longo prazo**: sequência, nível/XP, meta de hoje, marcos explícitos, heatmap de 30 dias e barras dos últimos 7 dias.
- **Gráfico diário** (foco/pausa/ocioso empilhados).
- **Principais focos por tarefa** (top 5) com tempo e ciclos.
- Limpeza de dados com confirmação (semana, mês ou tudo).

### Modo Compacto

- Interface mínima para telas pequenas.
- **Grade expansível** dentro do modo compacto.
- Menu de ações (concluir/pular/excluir) no display de tarefa.
- Prompt pós-pausa para continuar ou abrir a grade.

### Notificações

- **Nenhuma** — sem notificação.
- **Normal** — notifica a cada pausa.
- **Extra** — notifica 30s antes da pausa, 60s antes do fim da pausa e no início.
- **Lembrete de extensão de foco** — quando o app está oculto ou no tray, a janela de extensão pode disparar um aviso nativo.
- **Som de notificação** — sino padrão do app ou um som alternativo incluído.
- **Assistente de voz** — aviso sonoro sobre status da sessão.

### Aparência e Sistema

- **Tema escuro** com opção de seguir o tema do sistema.
- **Barra de título nativa** — alterna entre custom e nativa do SO.
- **Sempre no topo** — mantém a janela acima das demais.
- **Minimizar/Fechar para bandeja** com indicador de progresso no ícone.
- **Abrir no login** (macOS/Windows).

### Atalhos de Teclado

- `Alt+Shift+H` — Ocultar app.
- `Alt+Shift+S` — Mostrar app.
- `Alt+Shift+T` — Alternar tema.
- `Ctrl+Z` / `Ctrl+Shift+Z` — Desfazer/Refazer em Tarefas.

### Idiomas

- Português (BR), Inglês, Espanhol, Japonês, Chinês, Alemão e Francês.
- Detecção automática do idioma do sistema.

### Tela cheia durante pausas

- Ocupa a tela inteira durante a pausa para incentivar o descanso.
- Estabilidade em estados compacto/minimizado/oculto.

## 🚧 Em desenvolvimento

Melhorias pensadas a partir de feedback real de usuários que lidam com dificuldade de foco e TDAH. Veja detalhes em [docs/IMPROVEMENTS.md](docs/IMPROVEMENTS.md).

- **Presets de cadência** — Só começa (5/1), Sprint (10/3), Clássico (25/5), Flow (50/10).
- **Sugestão de pausa** — dicas rotativas (beber água, alongar, respirar) para evitar doomscroll.

## 💻 Instalação

Os artefatos publicados em Release atualmente cobrem Windows e Linux.
Build para macOS está disponível via código-fonte (`pnpm tauri build`).

Baixe a versão mais recente na [página de Releases](https://github.com/cjdduarte/pomodoroz/releases/latest).

> **Nota de update in-app:** o canal automático no app está focado atualmente em Windows (NSIS) e Linux (AppImage).

### Scripts de instalação local

```sh
./scripts/install.sh
./scripts/install.ps1
./scripts/uninstall.sh
./scripts/uninstall.ps1
```

### Compilar do Código-Fonte

```sh
pnpm install
pnpm build:renderer
pnpm tauri build --no-bundle
pnpm tauri build --bundles appimage,deb,rpm
pnpm tauri build --bundles nsis
```

## 🛠️ Desenvolvimento

### Requisitos

- Node.js v24
- pnpm v12
- Rust 1.100.1 (fixado em `rust-toolchain.toml`)

### Comandos

```sh
pnpm dev:app          # Tauri + Vite renderer
pnpm lint             # Lint (renderer)
pnpm typecheck:renderer
pnpm test:run
pnpm build:renderer
pnpm tauri build --no-bundle
cargo check --manifest-path src-tauri/Cargo.toml
```

### Stack

- Tauri 2.13
- React 19 + Vite 8 + TypeScript 6
- React Router 8 + Redux Toolkit 2
- @dnd-kit (arrastar e soltar)
- Styled Components
- i18next
- Scripts pnpm centralizados no root, com shell do renderer em `app/renderer` e backend nativo em `src-tauri`

## 🤝 Contribuindo

Veja [CONTRIBUTING.md](CONTRIBUTING.md) para detalhes.

## 🔒 Privacidade

Pomodoroz **não coleta nenhum dado**. Todas as informações (tarefas, configurações, estatísticas) ficam armazenadas localmente na sua máquina.

## 📄 Licença

MIT © [Carlos Duarte](https://github.com/cjdduarte)

Trabalho original: MIT © [Roldan Montilla Jr](https://github.com/roldanjr) — [Pomatez](https://github.com/zidoro/pomatez)
