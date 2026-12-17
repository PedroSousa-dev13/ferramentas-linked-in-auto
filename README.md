# linkedin-auto-apply

App desktop para candidaturas **Easy Apply** no LinkedIn, com um browser real
controlado por CDP (Chrome DevTools Protocol). Interface **Tauri 2 + React**
sobre um núcleo de automação em Rust.

| Pasta | O que é |
|---|---|
| [`app/desktop-v2/`](app/desktop-v2/) | **a app**: Tauri 2 + React + Tailwind 4 ([README](app/desktop-v2/README.md) — pré-requisitos, `tauri dev`, build) |
| [`app/linkedin-auto-apply/`](app/linkedin-auto-apply/) | o núcleo Rust (biblioteca): browser/CDP, fila, pesquisa, persistência ([README](app/linkedin-auto-apply/README.md) · [ROADMAP](app/linkedin-auto-apply/ROADMAP.md)) |

Os dados do utilizador vivem em `%LOCALAPPDATA%\LinkedInAutoApply`.

> ⚠️ Automação viola os Termos de Uso do LinkedIn. Risco de restrição ou
> banamento da conta. Teto sensato: **10–20 candidaturas/dia**. Use por sua
> conta e risco. Mantenha `dry_run = true` até validar o fluxo manualmente.

## Requisitos

- Windows 10/11.
- Rust estável (para o núcleo) e [Bun](https://bun.sh) (ou npm) para a UI.
- WebView2 (pré-instalado no Windows 11).
- Chrome, Edge ou Brave instalado, ou browser já aberto com `--remote-debugging-port`.

## Comandos rápidos

```powershell
# núcleo (testes)
cd app\linkedin-auto-apply
cargo test                  # 89 testes (79 unitários + 10 integração)

# app (desenvolvimento)
cd app\desktop-v2
bun run tauri dev
bun run tauri build         # instalador NSIS em src-tauri\target\release\bundle\nsis
```

## Como rodar

Em desenvolvimento (HMR):

```powershell
cd app\desktop-v2
bun install
bun run tauri dev
```

Ou instalar o build release:
`app\desktop-v2\src-tauri\target\release\bundle\nsis\LinkedIn Auto Apply_0.2.0_x64-setup.exe`.

Na primeira execução: escolher país e idioma, preencher Dados/Pesquisas/Respostas,
anexar o CV PDF, **Validar**, **Iniciar automação** (`Ctrl+Enter`) e fazer login
no LinkedIn na janela do browser que abre. Manter `dry_run = true`.

## CI e releases

- CI: [`.github/workflows/ci.yml`](.github/workflows/ci.yml) — testes do núcleo Rust + build/instalador da UI v2 (Bun, typecheck, `tauri build`).
- Release: [`.github/workflows/release.yml`](.github/workflows/release.yml) — em tags `v*`, valida que a tag corresponde à versão da UI v2 e publica o GitHub Release com o instalador NSIS.
- Releases antigos da interface egui (v0.1.0–v0.1.4) ficam no histórico do GitHub.

## Ficheiros locais

`config.json`, `profile.json`, `pending_questions.json`, `applied.csv`,
`chrome-profile/`, `debug/` e `target/` são gerados em tempo de execução/build
e estão no `.gitignore`. Os exemplos seguros são `config.example.json` e
`profile.example.json`.
