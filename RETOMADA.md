# RETOMADA — Pomodoroz

Status: snapshot operacional da sessão atual.
Última revisão: 2026-12-11.

## Fontes canônicas

- `AGENTS.md`
- `docs/IMPROVEMENTS.md`
- `docs/VERSIONS.md`
- `CHANGELOG.md`
- `openspec/changes/`

## Estado atual da sessão

- A baseline publicada é `26.12.1` (tag `v26.12.1`, release publicado em 2026-12-01 com o workflow de release verde). A próxima release é `26.12.2`, com changelogs datados de 2026-12-11; os manifests (`package.json`, `tauri.conf.json`, `Cargo.toml`, `Cargo.lock`) já estão em `26.12.2`, e a tag ainda não foi criada.
- A `26.12.2` traz a correção do nome do app nas notificações do Linux: o comando `show_desktop_notification` envia pelo `notify-rust` (dependência direta só no Linux, mesma versão transitiva do plugin) com `appname` = `productName`; Windows/macOS seguem no `tauri-plugin-notification`. O operador validou no modo dev (Linux/KDE) que o cabeçalho mostra "Pomodoroz".
- O CI da `main` falhava desde 2026-12-08 no `cargo audit` (`serde_json` 1.0.154 com RUSTSEC-2026-0649, -0650 e -0659). Em 2026-12-11 entraram atualizações pequenas (pnpm 12.29.0, `serde` 1.0.230, `serde_json` 1.0.157, `pin-project-lite` 0.2.19 no lugar da 0.2.18 yanked, tooling e runtime JS em patch); `cargo audit --deny warnings` ficou limpo localmente. Detalhes em `docs/VERSIONS.md`.
- Em 2026-12-01 a `main` recebeu e enviou para `origin`, um commit por bloco: correção dos advisories de `cookie`/`url`, pnpm 12.25.1, tooling e runtime JS (React Router 8.5.3, i18next 27.2, RTK 2.16, styled-components 6.7), lock Rust renovado, Tauri 2.13 (Linux em GTK 0.19, WebKitGTK 3, wry 0.58) e Rust 1.100.1.
- Em 2026-12-01 o operador validou no app em modo dev (Linux), já com Tauri 2.13: tray, atalhos globais, esconder/mostrar janela com foco, modo compacto e redimensionamento, exportar/importar tasks, notificação, som, troca de idioma e navegação Tasks/Statistics.
- O gate do CI (lint, typecheck, testes, build, fmt, clippy, check, test e `cargo audit --deny warnings`) passou localmente em cada bloco, só no Linux; as exceções do audit estão em `src-tauri/.cargo/audit.toml` (zbus/zvariant e `chrono`).
- O pnpm lista `@reduxjs/toolkit` aguardando aprovação de `skills` (`pnpm approve`); não foi aprovado e o gate passa sem isso.
- Segurados, com motivo em `docs/VERSIONS.md`: TypeScript 6.0.3 e Node 24.
- OpenSpec: versão normativa e fluxo definidos na [política central](../../OPENSPEC_PROJETOS.md) e no [mantenedor](../../_manutencao/openspec-atualizar.sh), em `NORMATIVE_OPENSPEC_VERSION`; sem pin local.
- A change `complete-updater-task-cleanup` está em 9/10 tarefas; `align-rust-toolchain-automation`, `patch-event-listener-advisory` e `address-audit-hardening-findings` estão completas, aguardando leitura guiada e decisão de archive.

## Bloqueios

- Sem `pwsh` local: `scripts/check-updates.ps1`, `scripts/install.ps1` e `scripts/uninstall.ps1` só foram revisados estaticamente.
- O CI de 2026-12-01 passou em Linux e Windows com Tauri 2.13, Rust 1.100.1 e o action fixado por SHA, e o workflow de release (NSIS/AppImage) da `v26.12.1` passou; o updater N→N+1 com essas versões ainda não foi validado manualmente.
- Validações manuais herdadas da 26.11.1 ainda pendentes: reset de foco com "mover para Ocioso" após mais de 2 min de foco, alerta de armazenamento cheio, pausa especial ao reabrir o app dentro da janela, link Markdown abrindo no navegador, segunda instância sem tray duplicado, drag durante foco, popup de Tasks e updater N→N+1 para NSIS/AppImage.

## Próximo passo

Enviar os commits para `origin`, confirmar o CI verde na `main` e rodar `./scripts/release.sh 26.12.2` (ou `--no-push` e enviar à mão). Se a release não sair em 2026-12-11, corrigir a data nos dois changelogs antes da tag.
