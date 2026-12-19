# LinkedIn Auto Apply — UI v2 (Tauri 2 + React)

Interface nova do LinkedIn Auto Apply: janela desktop nativa (Tauri 2 + WebView2)
com frontend React 19 + Vite + Tailwind 4. Substitui a UI egui
(`app/linkedin-auto-apply/src/ui.rs`) ao fim de uma migração por fases.

> ⚠️ Automação viola os Termos de Uso do LinkedIn. Risco de restrição ou banimento
> da conta. Teto sensato: 10–20 candidaturas/dia. Use por sua conta e risco.

## Estado

- **P0 concluída** — scaffold, tokens do design system, rota `/styleguide`, shell mínimo.
- **P1 (próxima)** — comandos Tauri (`invoke`/`emit`) + `runner.rs` extraído do core.
- Plano completo e checklist: nota *Plano - UI v2 Tauri (freebuff)* no cofre Obsidian
  do projeto (pasta `LinkedIn_Auto_Apply` do cofre do utilizador).

A app egui antiga continua a funcionar e fica congelada até haver paridade.

## Pré-requisitos

- Windows 10/11 com WebView2 (pré-instalado no Win11).
- Rust estável (igual ao usado pela app egui).
- [Bun](https://bun.sh) (ou npm) para o frontend.

## Comandos

```powershell
cd app\desktop-v2

bun install            # dependências do frontend + Tauri CLI
bun run tauri dev      # abre a janela com HMR (frontend em Vite, shell em Rust)
bun run typecheck      # tsc --noEmit
bun run build         # build de produção do frontend (dist/)
bun run tauri build    # bundle do instalador (NSIS) + .exe
```

Para QA visual rápido no browser (sem compilar o shell), o frontend tem um
estado de exemplo em `src/lib/mock.ts` que só entra em dev e sem a ponte
Tauri. O dev corre na porta 5299 (`vite.config.ts`); `bun run dev -- --port
<outra>` se mudares de porta.

## Estrutura

```
desktop-v2/
├─ src/                    # frontend React
│  ├─ app/                 # composição por feature (chega na P2)
│  ├─ components/          # primitivos reutilizáveis (chega na P2)
│  ├─ lib/                 # utilitários puros
│  ├─ styleguide/          # tokens como dados + página do design system
│  ├─ data.ts              # constantes (navegação, avisos)
│  ├─ router.tsx           # router History API mínimo (/ e /styleguide)
│  └─ styles.css           # tokens @theme (Tailwind 4) — fonte de verdade
└─ src-tauri/              # shell Rust
   ├─ src/lib.rs           # run() (comandos/eventos entram na P1)
   ├─ tauri.conf.json      # janela, bundler NSIS, ícones
   └─ icons/               # derivados de ../linkedin-auto-apply/assets
```

## Design system

A estética segue o projeto de referência freebuff "Tasky" (fotos de fundo, painéis
frost, motion, command palette), com o hue primário em **azul LinkedIn `#0A66C2`**.
A rota **/styleguide** mostra todos os tokens vivos. Fonte de verdade:
`src/styles.css` (`@theme`) + `src/styleguide/tokens.ts`.