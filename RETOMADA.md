# RETOMADA — Pomodoroz

Status: snapshot operacional da sessão atual.
Última revisão: 2026-12-01.

## Fontes canônicas

- `AGENTS.md`
- `docs/IMPROVEMENTS.md`
- `docs/VERSIONS.md`
- `CHANGELOG.md`
- `openspec/changes/`

## Estado atual da sessão

- A baseline publicada é `26.11.2`. A próxima release é `26.12.1`, com changelogs datados de 2026-12-01; a tag ainda não foi criada e os manifests seguem em `26.11.2` até o `release.sh` rodar o `version:sync`.
- Em 2026-12-01 a `main` recebeu e enviou para `origin`, um commit por bloco: correção dos advisories de `cookie`/`url`, pnpm 12.25.1, tooling e runtime JS (React Router 8.5.3, i18next 27.2, RTK 2.16, styled-components 6.7), lock Rust renovado, Tauri 2.13 (Linux em GTK 0.19, WebKitGTK 3, wry 0.58) e Rust 1.100.1.
- Em 2026-12-01 o operador validou no app em modo dev (Linux), já com Tauri 2.13: tray, atalhos globais, esconder/mostrar janela com foco, modo compacto e redimensionamento, exportar/importar tasks, notificação, som, troca de idioma e navegação Tasks/Statistics.
- O gate do CI (lint, typecheck, testes, build, fmt, clippy, check, test e `cargo audit --deny warnings`) passou localmente em cada bloco, só no Linux; as exceções do audit estão em `src-tauri/.cargo/audit.toml` (zbus/zvariant e `chrono`).
- O pnpm 12.25.1 lista `@reduxjs/toolkit` aguardando aprovação de `skills` (`pnpm approve`); não foi aprovado e o gate passa sem isso.
- Segurados, com motivo em `docs/VERSIONS.md`: TypeScript 6.0.3 e Node 24.
- OpenSpec: versão normativa e fluxo definidos na [política central](../../OPENSPEC_PROJETOS.md) e no [mantenedor](../../_manutencao/openspec-atualizar.sh), em `NORMATIVE_OPENSPEC_VERSION`; sem pin local.
- A change `complete-updater-task-cleanup` está em 9/10 tarefas; `align-rust-toolchain-automation`, `patch-event-listener-advisory` e `address-audit-hardening-findings` estão completas, aguardando leitura guiada e decisão de archive.

## Bloqueios

- Sem `pwsh` local: `scripts/check-updates.ps1`, `scripts/install.ps1` e `scripts/uninstall.ps1` só foram revisados estaticamente.
- O CI de 2026-12-01 passou em Linux e Windows com Tauri 2.13, Rust 1.100.1 e o action fixado por SHA; o workflow de release (NSIS/AppImage) só roda com a tag e ainda não foi exercitado com essas versões.
- Validações manuais herdadas da 26.11.1 ainda pendentes: reset de foco com "mover para Ocioso" após mais de 2 min de foco, alerta de armazenamento cheio, pausa especial ao reabrir o app dentro da janela, link Markdown abrindo no navegador, segunda instância sem tray duplicado, drag durante foco, popup de Tasks e updater N→N+1 para NSIS/AppImage.

## Próximo passo

Rodar `./scripts/release.sh 26.12.1` (ou `--no-push` e enviar à mão) e acompanhar o workflow de release. Se a release não sair em 2026-12-01, corrigir a data nos dois changelogs antes da tag.
