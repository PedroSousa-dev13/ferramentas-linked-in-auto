# linkedin-auto-apply

App desktop nativo (Rust + egui) para candidaturas **Easy Apply** no LinkedIn,
com um navegador real controlado por CDP (Chrome DevTools Protocol).

> ⚠️ **Leia antes de usar**
>
> - Automação **viola os Termos de Uso do LinkedIn**. O risco real é a conta ser
>   **restrita ou banida**. Use por sua conta e risco.
> - O app traz proteções (limite diário, delays aleatórios, intervalo entre
>   envios e `dry_run`), mas nenhum script é indetectável.
> - **Nunca rode com volume alto**: 10–20 candidaturas/dia é o teto sensato.
> - Só funciona com vagas de **Easy Apply** (formulário dentro do LinkedIn).

## O que faz

- **Dashboard «Início»** como ecrã de entrada, com a organização de um painel
  clássico: saudação no topo ("Olá, {nome}!"), cartão destaque azul com as
  candidaturas de hoje (enviadas vs. limite, dry run, puladas, pendentes),
  cartão de ação com o próximo passo (checklist de 5 passos: país/idioma →
  dados + CV → pesquisas → respostas → validar), secção **Configuração** em
  grelha (Dados e CV · Pesquisas · Respostas, clicáveis), secção **Últimas
  vagas** e coluna direita com **Sessão** (modo + iniciar), **Pendentes** e
  **Atividade · 7 dias**.
- **Barra lateral clara e plana** com a marca no topo, navegação com ícones
  (Início, Fila, Pendentes, Dados, Pesquisas, Respostas, Estatísticas,
  Histórico), botão **Ritmo e limites**, cartão de lembrete no rodapé (modo,
  hoje, aviso ToS, "Editar limites") e botão **Idioma e país**. O modo de
  execução e os limites editam-se no modal **Ritmo e limites**, fora da
  navegação.
- **Header por secção** com ações em botões circulares (Guardar, Validar,
  Ritmo) e o botão **Iniciar automação** / Pausar·Parar. A fila mantém a lista
  densa (com filtros em chips, navegação `J`/`K` ou setas e pesquisa) e o
  inspetor à direita — que só aparece na Fila e em Pendentes; nas restantes
  secções o conteúdo usa a largura toda. No inspetor: **abrir a vaga no
  LinkedIn** (botão ou duplo-clique na linha), ações sobre o registo
  (**Candidatada**, **Pendente**, **Falhou**, **Eliminar**) e editor de
  respostas com contador de 300 caracteres e variáveis `{{first_name}}`,
  `{{phone}}`, etc.
- **Janela maximizada com bordas** ao abrir (não é fullscreen sem molduras);
  o executável release é GUI (não abre janela de terminal).
- **Idioma e país logo no arranque** quando ainda não estão escolhidos: a janela
  abre com o diálogo de configuração inicial e só conclui com ambos selecionados
  (a escolha fica guardada de imediato em `config.json`).
- **Validação legível:** ao iniciar, a mensagem lista os erros concretos e o
  painel de validação aparece no topo da secção.
- **Tema claro e escuro**: botão de tema no header (lua/sol) alterna na hora e
  guarda a escolha em `config.json` (`theme: "light" | "dark"`).
- **Nítido em 4K**: o executável leva um manifest Windows com DPI awareness
  `PerMonitorV2`, pelo que a UI é desenhada à resolução física do monitor (sem
  esticamento por bitmap).
- **Pause/Resume global** no header e controlos de pacing no modal de ritmo
  (pausa aleatória entre ações, intervalo entre envios e limite diário).
- Interface completa: perfil, pesquisas, respostas e perguntas pendentes.
- Pesquisas geradas a partir de **país + cidade/código postal + palavras-chave**
  (ou modo manual com URLs próprias), sempre filtradas pelo país escolhido.
- **CV em PDF** escolhido por seletor de ficheiro e anexado de verdade via
  `DOM.setFileInputFiles` (não escreve o caminho no `value` do input).
- Preenche o formulário com respostas guardadas, escolhe opções de rádio e
  assinala checkboxes.
- Regista cada vaga num CSV (v2) com localização, país, motivo e duração.
- Secção **Estatísticas**: totais de todas as execuções — enviadas, taxa de
  sucesso e vagas puladas por motivo.
- Secção **Histórico**: registos do CSV agrupados por dia (mais recente
  primeiro), com estado, empresa, localização e ligação para a vaga.
- Exportação de relatório diário em **CSV ou JSON** a partir do Histórico.
- Modo **apenas listar vagas**: regista as vagas no CSV sem abrir formulários
  nem candidatar-se (não consome o limite diário).
- Guarda perguntas sem resposta em `pending_questions.json` para responder na
  UI; a execução seguinte já as preenche.
- Fecha o navegador que lançou (Stop, fim da execução ou fecho da app), sem
  processos órfãos.

## Requisitos

- Windows 10/11 (o seletor de CV usa a API nativa `GetOpenFileNameW`).
- Rust estável — testado com **1.100** (`rustup update stable`).
- Chrome, Edge ou Brave instalado (deteção automática) **ou** um browser já
  aberto com `--remote-debugging-port`.

## Compilar e correr

```powershell
cd linkedin-auto-apply
cargo run --release
```

Binário: `target\release\linkedin-auto-apply.exe`.

Criar um zip de distribuição (executável + README + ficheiros de exemplo):

```powershell
./scripts/package.ps1
# resultado: dist\linkedin-auto-apply-v0.1.4-windows-x64.zip
```

Criar o instalador Windows (requer [Inno Setup 6](https://jrsoftware.org/isinfo.php),
com `ISCC.exe` no PATH ou em `C:\Program Files (x86)\Inno Setup 6`):

```powershell
iscc /DMyAppVersion=0.1.4 installer\linkedin-auto-apply.iss
# resultado: dist\LinkedInAutoApply-Setup-0.1.4.exe
```

O instalador é por-utilizador (não pede admin), instala em
`%LOCALAPPDATA%\Programs\LinkedInAutoApply`, cria atalhos no Menu Iniciar (e,
opcionalmente, no Ambiente de Trabalho) e **não apaga os dados** na
desinstalação.

O ícone (tile azul `#0A66C2` com mala branca e visto) e a metadata do
executável são embutidos no build a partir de `assets/icon.ico` (ver
`build.rs`). Para regenerar o ícone (`icon.ico`, `icon.png` 512 e
`icon-64.png` usado na janela):

```powershell
./scripts/make-icon.ps1
```

### Release

O workflow `.github/workflows/release.yml` corre em tags `v*`: valida que a tag
coincide com a versão do `Cargo.toml`, corre os testes, compila o exe, o zip
portátil e o instalador, e publica uma GitHub Release com os dois artefactos
(`LinkedInAutoApply-Setup-<ver>.exe` e `linkedin-auto-apply-v<ver>-windows-x64.zip`).
O `ci.yml` compila o instalador em cada PR/push para validar o `.iss` (sem
publicar). Sem assinatura de código, o SmartScreen avisa no primeiro arranque.

## Modos de execução (Sessão / Ritmo e limites)

O seletor de modo vive no cartão **Sessão** do ecrã Início e no modal
**Ritmo e limites** (barra lateral → «Editar…»). Tem três opções — cada uma guarda
`dry_run`/`list_only` em `config.json` de imediato (não é preciso passar pela
Configuração nem editar JSON) e é mostrada depois como *chip* na barra superior:

| Modo | `list_only` | `dry_run` | Comportamento |
|---|---|---|---|
| **Apenas listar vagas** | true | true | Lê e filtra as vagas, regista no CSV. Não abre formulários nem gasta o limite diário. |
| **Dry run (preencher sem enviar)** | false | true | Preenche o formulário Easy Apply todo, mas nunca clica em Submeter. |
| **Envio real** | false | false | Submete candidaturas a sério, com intervalo e limite diário. |

A escolha persiste entre sessões e volta a aparecer selecionada ao reabrir a
app. Enquanto a automação corre, o seletor fica desactivado.

## Primeira execução

1. O app abre no **Início** (dashboard). O cartão do próximo passo mostra o
   que falta; o modo de execução escolhe-se no cartão **Sessão** à direita (ou
   em **Ritmo e limites → Editar…**, na barra lateral) — a escolha fica
   guardada de imediato. Use **Apenas listar** ou **Dry run**.
2. No fundo da barra lateral, em **Idioma e país**, escolha o idioma e o país. O país:
   - filtra as pesquisas e as vagas processadas;
   - aplica automaticamente o prefixo telefónico ao número guardado;
   - define o formato esperado do código postal.
3. Na secção **Dados**, preencha nome, email, telefone, ligações e escolha o
   **PDF do currículo** com **Anexar PDF**.
4. Na secção **Pesquisas**, defina palavras-chave e cidade/código postal (modo
   automático) ou cole URLs do LinkedIn (modo manual).
5. Na aba **Respostas**, ajuste as respostas de texto/escolha e as palavras de
   exclusão.
6. Clique em **Validar** (no header) e depois em **Iniciar automação**.
7. Por omissão a app abre o browser com o **perfil onde já tens sessão do
   LinkedIn** (Brave/Chrome/Edge detetados automaticamente) — não precisas de
   fazer login. **Fecha todas as janelas desse navegador antes de iniciar**; o
   perfil só suporta uma instância e a app fecha o browser no fim. A opção
   **Reutilizar sessão guardada** na secção **Dados** permite voltar ao perfil
   dedicado (`user_data_dir`) e fazer login nessa janela.
8. Com o modo **Apenas listar** ou **Dry run** o formulário pode ser preenchido
   até ao fim, mas nada é submetido. Confirme no CSV antes de mudar para
   **Envio real**.

Atalho: `Ctrl+Enter` inicia a automação.

A secção **Estatísticas** agrega o CSV de todas as execuções:
enviadas, taxa de sucesso (enviadas ÷ tentativas), dry runs e puladas por
motivo. A secção **Histórico** mostra os registos agrupados por dia, mais
recente primeiro; cada dia resume vagas, enviadas, puladas e falhadas, e
cada linha liga à vaga no LinkedIn. Os botões **CSV**/**JSON** de cada dia
exportam `report-<dia>.csv` ou `report-<dia>.json` para a pasta do
`applied.csv` (o caminho completo aparece na mensagem de confirmação).

## Modos de pesquisa

| Modo | Config | Comportamento |
|---|---|---|
| Automático | `auto_searches: true` | Gera uma URL por combinação de palavra-chave × localização. A localização é `código postal, país` (ou `cidade, país`); sem ambos, usa o país. |
| Manual | `auto_searches: false` | Usa as URLs de `searches`, mas **descarta** as que não pertencem ao país. Sem URLs válidas, a execução não arranca. |

Nunca há fallback silencioso para outro país. As URLs geradas incluem
`f_AL=true` (Easy Apply), `f_TPR=r86400` (últimas 24 h) e, opcionalmente,
`f_WT=2` (remoto).

## Campos de configuração

`config.json` é gerido pela UI, mas pode ser editado com a app fechada. Há
backup `.bak` e escrita atómica; JSON inválido é preservado como
`config.json.invalid-<timestamp>.bak` e o erro aparece na UI.

Se `user_data_dir` apontar para o perfil normal do navegador
(ex.: `%LOCALAPPDATA%\BraveSoftware\Brave-Browser\User Data`), a app abre esse
mesmo perfil — com os teus logins e cookies — através de uma junction em
`%LOCALAPPDATA%\linkedin-auto-apply\browser-profile`. É necessário porque o
Chromium 136+ (Brave incluído) ignora `--remote-debugging-port` quando o
`--user-data-dir` é o caminho predefinido. Nesse modo o navegador tem de estar
fechado antes de arrancar a app e é fechado no fim da execução.

| Campo | Significado |
|---|---|
| `launch_browser` | `true`: o app abre o browser. `false`: liga-se a um browser já aberto na porta `cdp_port`. |
| `use_browser_session` | `true` (padrão): abre o perfil normal do Brave/Chrome/Edge com os logins/cookies do LinkedIn; `false`: usa `user_data_dir` (perfil dedicado). |
| `browser_path` | Vazio = deteta Brave/Chrome/Edge; ou caminho do executável. |
| `user_data_dir` / `profile_directory` | Diretório de perfil. Pode ser o perfil normal do navegador (`...\Brave-Browser\User Data`) para reutilizar os logins existentes, ou um perfil dedicado. |
| `language` / `country` | Idioma e país escolhidos. O país é obrigatório no modo automático. |
| `theme` | Tema da interface: `"light"` (padrão) ou `"dark"`. Também se alterna no botão de tema do header. |
| `city` / `postal_code` | Localização usada nas pesquisas. O código postal tem prioridade sobre a cidade. |
| `keywords` | Palavras-chave do modo automático (uma por linha na UI). |
| `auto_searches` | `true` gera pesquisas; `false` usa `searches`. |
| `remote_only` | Acrescenta `f_WT=2` (apenas remoto). |
| `searches` | URLs manuais (modo avançado/fallback explícito). |
| `resume_path` | PDF escolhido pelo seletor de ficheiros. |
| `max_pages_per_search` | Páginas lidas por pesquisa (botão Next, paginação ou scroll). |
| `max_applications_per_day` | Limite duro de envios reais por dia (máx. 50; aviso acima de 20). |
| `application_interval_ms` | Intervalo mínimo entre envios (padrão 15 min). |
| `min_delay_ms` / `max_delay_ms` | Pausa aleatória entre ações. |
| `dry_run` | `true` = preenche e descarta no fim, sem submeter. |
| `list_only` | `true` = apenas regista as vagas (`LISTED`), sem abrir formulários nem candidatar-se; não consome o limite diário e não exige CV. |
| `skip_already_listed` | `true` (padrão) = ignora vagas já registadas como `LISTED` em execuções anteriores, mostrando só as novas. Desative para voltar a processar vagas já listadas. |
| `log_file` | CSV de registo (padrão `applied.csv`). Caminhos relativos resolvem contra a pasta de dados; absolutos ficam como estão. |
| `screenshot_on_error` | Guarda PNG em `debug/` (dentro da pasta de dados) quando algo falha. |

`interactive` é legado (o fluxo atual é todo na UI) e pode ser ignorado.

## CV (PDF)

- O botão **Anexar PDF** abre o seletor nativo do Windows (Common Item Dialog,
  `IFileOpenDialog` — não a API legada `GetOpenFileNameW`, que crashava com
  extensões shell modernas).
- O ficheiro tem de existir, ser `.pdf` e não estar vazio; caso contrário a
  validação bloqueia o arranque.
- No formulário, o upload é feito por CDP sobre o `input[type=file]`; se o
  LinkedIn não expuser o input, a vaga fica como `NEEDS_ANSWERS`.

## Perguntas pendentes

Quando uma pergunta não tem resposta, a vaga é registada como `NEEDS_ANSWERS` e
a pergunta entra na aba **Pendentes**. Ao gravar uma resposta:

- é criada/atualizada uma regra em `profile.json` (os aliases são fundidos, sem
  duplicar regras equivalentes);
- respostas do tipo ficheiro atualizam o `resume_path`;
- a pergunta sai da lista persistida.

## Ficheiros gerados

Todos os dados vivem numa pasta própria do utilizador, independentemente do
diretório de trabalho ou do atalho usado:

- **Windows:** `%LOCALAPPDATA%\LinkedInAutoApply`
- **Override:** variável de ambiente `LAA_DATA_DIR` (testes/instalação portátil)
- **Fallback (não-Windows):** `./data`

No primeiro arranque, se a pasta de dados ainda não tiver `config.json`, os
ficheiros antigos encontrados no diretório de trabalho (`config.json`,
`profile.json`, `pending_questions.json`, `applied.csv` e respetivos `.bak` e
`chrome-profile/`) são migrados automaticamente (o `chrome-profile/` por
`rename`, com cópia recursiva em fallback) e a UI mostra um aviso. Nada é
sobrescrito. A pasta também aparece na secção **Dados**, com o botão
**Abrir pasta**.

| Ficheiro | Conteúdo |
|---|---|
| `config.json` | Configuração (pode conter caminhos pessoais). |
| `profile.json` | Respostas com dados pessoais. |
| `pending_questions.json` | Perguntas por responder. |
| `applied.csv` | Registo v2: `timestamp,job_id,titulo,empresa,localizacao,pais,url,status,observacao,duracao_ms`. |
| `report-<dia>.csv` / `report-<dia>.json` | Relatório diário exportado a partir do Histórico. |
| `chrome-profile/` | Perfil do browser (sessão LinkedIn). |
| `debug/*.png` | Capturas de erro, se ativado. |

Estes ficheiros estão no `.gitignore`; os exemplos `config.example.json` e
`profile.example.json` são seguros para partilhar.

Estados do CSV: `SENT`, `DRY_RUN`, `LISTED`, `SKIPPED_ALREADY_APPLIED`,
`SKIPPED_KEYWORD`, `SKIPPED_COUNTRY`, `NO_EASY_APPLY`, `NEEDS_ANSWERS`,
`FAILED`. Por omissão, `LISTED` também deduplica entre execuções
(`skip_already_listed: true`): só aparecem vagas ainda não vistas. Se quiser
candidatar-se depois a uma vaga que já listou, desactive **Ignorar vagas já
listadas** na secção **Pesquisas**.

## Comandos

```powershell
cargo build                 # debug
cargo test                  # 88 testes unitários + 10 de integração (98)
cargo build --release
cargo fmt
./scripts/make-icon.ps1     # regenera assets/icon.ico, icon.png e icon-64.png
./scripts/package.ps1       # zip de release
iscc /DMyAppVersion=0.1.4 installer\linkedin-auto-apply.iss  # instalador
```

CI: `.github/workflows/ci.yml` **na raiz do repositório** (Windows: build de
todos os alvos, testes, build release, pacote e compilação do instalador). O
zip e o `Setup` são publicados como artefactos da CI. O workflow
`.github/workflows/release.yml` publica a GitHub Release em tags `v*`.

## Arquitetura

```
build.rs           → ícone, metadata e manifest Windows (DPI PerMonitorV2)
installer/         → script Inno Setup do instalador Windows
src/main.rs        → arranque, migração de dados, ícone da janela, config/profile tolerantes
src/paths.rs       → pasta de dados (%LOCALAPPDATA%\LinkedInAutoApply), resolução de caminhos e migração
src/ui.rs          → shell (sidebar, header, modais), fila, docs, validação, thread da automação
src/dashboard.rs   → ecrã Início: prontidão (checklist), agregações diárias e cartões
src/theme.rs       → design system (cores, tipografia, componentes egui)
src/file_picker.rs → seletor nativo de PDF (GetOpenFileNameW)
src/browser.rs     → BrowserSession/CDP, lançamento, eval JS, upload, screenshots
src/linkedin.rs    → fluxo Easy Apply, filtro de país, paginação, pendentes
src/search.rs      → geração/filtragem de pesquisas, encoding de URLs
src/countries.rs   → países, prefixos, locales, formatos postais
src/validation.rs  → validação pré-execução e pesquisa de respostas
src/profile.rs     → respostas/escolhas/aliases
src/pending.rs     → store de perguntas pendentes
src/logging.rs     → CSV v2, migração do v1, deduplicação e contagens
src/persist.rs     → escrita atómica, backups e recuperação de JSON inválido
src/config.rs      → schema de config.json
```

Fluxo por vaga: lista cards → abre detalhes → Easy Apply → preenche passos →
anexa CV se necessário → **Submit** (se `dry_run: false`) → CSV → delay.

## Checklist de dry-run (manual)

1. `dry_run` ativo e `max_applications_per_day` ≤ 5.
2. Uma palavra-chave e um código postal do país escolhido.
3. **Validar** sem erros; confirmar o número de pesquisas.
4. Iniciar e observar a primeira vaga: campos preenchidos, CV anexado (se
   pedido) e nenhum clique em Submit.
5. Confirmar no CSV: linhas `DRY_RUN` e/ou `NEEDS_ANSWERS` com localização e
   país corretos.
6. Parar a automação e confirmar que não ficou nenhum processo do browser.
7. Só então equacionar `dry_run = false`.

## Limitações conhecidas

- Campos *typeahead* (empresa/universidade) podem não casar com as respostas.
- Perguntas fora do padrão (ensaios, assessments) ficam `NEEDS_ANSWERS`.
- O LinkedIn muda o HTML com frequência; os seletores estão centralizados em
  `src/linkedin.rs` (`JS_*`). Use `screenshot_on_error` para depurar.
  Desde 2026-11 a lista de vagas usa `componentkey="job-card-component-ref-<id>"`
  com classes ofuscadas; `li[data-occludable-job-id]` fica como fallback.
- O motor CDP (`chromiumoxide 0.7`) não conhece eventos novos do Chrome/Brave
  (`Page.frameRequestedNavigation`). Esses eventos são ignorados de propósito em
  `src/browser.rs`; não os trate como erro fatal, ou a app perde o controlo do
  browser (o browser continua aberto e a app mostra *send failed because
  receiver is gone*).
- O idioma altera o locale do browser **apenas quando o app o lança**
  (`--lang`/`--accept-lang`); com browser externo, o locale é o do browser.
- A UI tem textos em português e inglês através de `src/i18n.rs` (`l(pt, en)`),
  com `config.language = "English"` para inglês; por omissão é português. O
  mesmo campo controla o locale do browser quando a app o lança.
- Só Windows (picker nativo; `taskkill` no fecho do browser).

## Problemas comuns

| Sintoma | Causa provável / solução |
|---|---|
| `STATUS_ACCESS_VIOLATION` ao abrir | Versões antigas usavam `rfd`; o seletor nativo atual não tem esse problema. Recompile. |
| Perfil bloqueado / browser não abre | Feche processos `chrome`/`msedge` antigos ou apague `chrome-profile/SingletonLock`. |
| Nenhuma vaga processada | País sem pesquisas correspondentes, palavras-chave vazias ou modo manual sem URLs do país. A validação indica o motivo. |
| `NEEDS_ANSWERS` repetido | Responda na aba **Pendentes** ou ajuste os `match` em **Respostas**. |
| Erro ao abrir o navegador / junction | Fecha **todas** as janelas do browser e tenta novamente. O erro completo fica em `%LOCALAPPDATA%\LinkedInAutoApply\debug\browser-error.txt`. |
| Login perdido | O perfil com sessão expirou; abre o browser normal e faz login uma vez, ou desativa "Reutilizar sessão guardada" e usa o perfil dedicado. |
