# linkedin-auto-apply (núcleo)

Núcleo de automação em Rust para candidaturas **Easy Apply** no LinkedIn, com
um navegador real controlado por CDP (Chrome DevTools Protocol).

> ⚠️ **Leia antes de usar**
>
> - Automação **viola os Termos de Uso do LinkedIn**. O risco real é a conta ser
>   **restrita ou banida**. Use por sua conta e risco.
> - O núcleo traz proteções (limite diário, delays aleatórios, intervalo entre
>   envios e `dry_run`), mas nenhum script é indetectável.
> - **Nunca corras com volume alto**: 10–20 candidaturas/dia é o teto sensato.
> - Só funciona com vagas de **Easy Apply** (formulário dentro do LinkedIn).

## Onde está a interface

Este crate é **biblioteca** (sem binário). A interface vive em
[`app/desktop-v2`](../../desktop-v2/) — Tauri 2 + React — e consome este núcleo
por path dependency. A interface egui que vivia aqui foi removida em
2026-12-17 (migração concluída).

```powershell
cd app\desktop-v2
bun install
bun run tauri dev      # abre a app com HMR
```

## Módulos

| Módulo | Papel |
|---|---|
| `browser` | predefinido do Windows (exe real pelo registry) + perfil real do browser (sessões preservadas); instância persistente com re-anexação e takeover com confirmação (D-01); a app nunca fecha o browser |
| `linkedin` | fluxo do LinkedIn: listar vagas, formulários, respostas, pacing |
| `search` | construção de URLs de pesquisa a partir de keywords + localização |
| `queue` | modelo da fila: itens, filtros, limite diário, validação do pacing |
| `runner` | orquestração do run (start/pause/stop) — usada pelo shell Tauri |
| `events` | `UiEvent` — Canal runner → UI (neutro, sem egui) |
| `stats` | agregações puras do Início (prontidão, contagens, atividade) |
| `config` / `profile` / `pending` | dados do utilizador (JSON) |
| `persist` / `paths` / `logging` | escrita atómica, `%LOCALAPPDATA%`, CSV append-only |
| `validation` / `templates` / `countries` / `i18n` | validações, `{{variáveis}}`, países, PT/EN |

## Dados do utilizador

Em `%LOCALAPPDATA%\LinkedInAutoApply` (override: `LAA_DATA_DIR`):
`config.json`, `profile.json`, `pending_questions.json`, `applied.csv` e
`debug/`. Exemplos seguros: `config.example.json` e `profile.example.json`.

## Comandos

```powershell
cd app\linkedin-auto-apply
cargo test           # 89 testes (79 unitários + 10 integração)
cargo build          # biblioteca
```