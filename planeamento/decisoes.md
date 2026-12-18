# Registo de decisões técnicas — linked_in_auto

Formato: número crescente (D-xx), data, contexto, decisão, consequências.
Decisões de arquitetura mais detalhadas vivem também no cofre Obsidian
(`LinkedIn_Auto_Apply/Decisões Técnicas.md`, ADR-17/ADR-19).

## D-01 — Browser: perfil real do vendor via CDP (não OS open, não cópia de perfil)

**Data:** 2026-12-18
**Estado:** implementado neste branch (`PedroSousa-dev13/fix-linkedin-profile-session`)

### Contexto / sintoma

O dono reportou (2026-12-18): ao correr as candidaturas, a app abria um
browser **com perfil novo, sem sessão do LinkedIn**, em vez de usar o perfil
real do browser escolhido.

### Causa raiz (diagnóstico)

O código em `main` (v0.2.0) lança o browser sempre com um **perfil dedicado**
(`--user-data-dir=<dados da app>\chrome-profile`). As sessões do utilizador só
entravam nesse perfil por **cópia** dos ficheiros essenciais do perfil real
(`use_real_profile: true` → `copy_profile_essentials`). Essa cópia é frágil:

- é um snapshot parcial (só cookies/login/localStorage) — o Chromium 136+
  protege cookies de autenticação (cookies de sessão, "Device Bound
  Sessions") contra perfis copiados/abertos por outro caminho: já tinha sido
  confirmado que a **junction** para o perfil real *apagava* os cookies de
  autenticação do perfil real (incidente 2026-12-16); a cópia sofre de
  problemas análogos de incompletude/invalidação — os logs da app mostram
  vários dias com "copiados 14 itens" e o utilizador continuar deslogado;
- para o Opera GX o mapeamento do caminho do perfil estava errado
  (`...\OPR\Opera GX\Default` + join com `Default` criava `Default\Default`),
  logo a cópia nem arranjava;
- se o browser real estivesse aberto, os ficheiros ficavam bloqueados e a
  cópia abortava (erro explícito, mas também sem sessão).

Ou seja: o design "perfil dedicado + cópia" nunca garantiu sessão estável, e
foi suplantado em decisão anterior (ADR-19 do cofre, 2026-12-17) pela
abordagem do perfil real direto. Este PR implementa essa decisão.

### Abordagens avaliadas

**(a) Hipótese do dono — abrir como hiperligação no browser padrão do Windows
(`start <url>` / shell open): rejeitada.**
- Prós: herda a sessão existente de facto (é o browser real do utilizador).
- Contras: **mata a automação**. O fluxo Easy Apply é todo CDP
  (chromiumoxide: avaliar JS, `DOM.setFileInputFiles`, eventos de rato reais
  `Input`). Um `start <url>` abre o browser sem porta de debug — não há como
  anexar, ler a fila, preencher formulários nem anexar o CV. Também não há
  controlo de ritmo/pausa nem de que janela/aba a app age. Sozinha, não serve.

**(b) CDP sobre o perfil real do vendor (escolhida).**
Lançar o executável já detetado (agora: browser predefinido do Windows via
registry → ProgId → `shell\open\command`, com fallbacks Opera GX/candidatos)
com o `User Data` real do vendor (`--user-data-dir=<LocalAppData>\…\User
Data`) + `--remote-debugging-port=0`, e ligar por CDP ao
`DevToolsActivePort` que o próprio browser escreve.
- Prós: as sessões são **as do próprio browser** (sem cópia, sem junction,
  nada que o Chromium 136+ possa invalidar); um User Data só aceita uma
  instância, por isso o caso "browser já aberto com esse perfil" é detetado
  pelo lockfile (`profile_in_use`) com mensagem clara em vez de falha
  silenciosa — o CDP não consegue anexar a uma instância sem porta de debug,
  e é exatamente esse caso que o lockfile apanha; a app **nunca** fecha o
  browser (é do utilizador): o job object e o `browser.close()` foram
  removidos; só a aba da app é fechada no fim.
- Contras: o browser tem de estar fechado antes de lançar (UDD mono-instância
  — intrínseco ao Chromium); o primeiro arranque com um browser onde nunca se
  fez login ao LinkedIn exige login manual uma vez (o `li_at` fica guardado no
  perfil real para as execuções seguintes).
- Nota: o caso "já aberto com o perfil" tem saída auxiliar já existente:
  `launch_browser=false` + o browser aberto com `--remote-debugging-port`
  (`discover_existing`).

**(c) Outras viáveis — rejeitadas.**
- Cópia de perfil (stat quo anterior): snapshot incompleto/instável (ver
  causa raiz) — removida com `copy_profile_essentials` e `use_real_profile`.
- Junction para o perfil real: rejeitada desde 2026-12-16 (apagava cookies de
  autenticação no Chromium/Brave 136+).
- Perfil dedicado com login manual por execução: era o problema original.

### Decisão

Implementar (b): browser predefinido do Windows (exe real pelo registry) com
fallbacks; lançamento com o `User Data` real do vendor e porta de debug
dinâmica; remoção do perfil dedicado (`user_data_dir`), da cópia
(`use_real_profile`, `copy_profile_essentials`) e do job object; UI atualizada
(sem o switch "usar o meu perfil", passa a mostrar o browser padrão e o perfil
real detetado).

### Consequências

- Config antiga com `user_data_dir`/`use_real_profile` continua a carregar
  (serde ignora campos desconhecidos); os campos deixam de existir.
- `%LOCALAPPDATA%\LinkedInAutoApply\chrome-profile` fica obsoleto (não é
  apagado — dados do utilizador não se apagam sem pedido).
- Testes atualizados (`vendor_user_data_dir` com Opera GX na raiz, parser do
  registry, família Chromium); 83 + 10 verdes.

### Fica para o dono decidir

- Remoção definitiva do pasta `chrome-profile` antiga nos dados locais (não
  tocado).
- Aceitação do fluxo "browser tem de estar fechado antes de lançar" (o erro
  já é claro e accionável; alternativa é `launch_browser=false`).
