// Tokens como dados, para o style guide. Fonte de verdade é styles.css
// (@theme); manter os dois em sintonia quando um token mudar.
//
// Adaptação à marca: o hue "inbox" do projeto de referência passou a
// azul LinkedIn #0A66C2 (mantivemos os nomes para compatibilidade com
// os componentes copiados da referência).

export type ColorToken = { name: string; value: string; use: string }

export const COLOR_GROUPS: { title: string; note: string; tokens: ColorToken[] }[] = [
  {
    title: 'Tinta e superfícies',
    note: 'Texto do mais forte ao mais calmo, depois linhas e fills de painéis brancos. muted passa AA em branco, hover e active.',
    tokens: [
      { name: 'ink', value: '#1c1d21', use: 'Títulos, texto principal' },
      { name: 'ink-2', value: '#3b3d44', use: 'Corpo, notas, ícones sobre frost' },
      { name: 'muted', value: '#61656e', use: 'Labels, contadores, meta' },
      { name: 'faint', value: '#b4b8c0', use: 'Placeholders, estrela idle (não-texto)' },
      { name: 'line', value: '#e8e9ec', use: 'Divisórias, bordas de campo' },
      { name: 'line-strong', value: '#d9dbe0', use: 'Anel de checkbox, keycaps' },
      { name: 'hover', value: '#f3f4f6', use: 'Fill de hover' },
      { name: 'active', value: '#eff0f3', use: 'Fill selecionado' },
      { name: 'paper', value: '#ffffff', use: 'Sidebar, linhas, sheets' },
    ],
  },
  {
    title: 'Hue primário e semânticos',
    note: 'O hue primário é o azul LinkedIn (marca); os semânticos cobrem ações da fila: enviada, falhada, pendente/pulada, agendada.',
    tokens: [
      { name: 'inbox', value: '#0a66c2', use: 'Marca, ações primárias, dry run/info, focus rings' },
      { name: 'inbox-2', value: '#0b7be0', use: 'Topo do gradiente do icon-chip' },
      { name: 'success', value: '#22b35e', use: 'Candidatura enviada, estado pronto' },
      { name: 'danger', value: '#ef4444', use: 'Falhou, ações destrutivas' },
      { name: 'warning (today)', value: '#ff9500', use: 'Pendente/pulada, avisos' },
      { name: 'upcoming', value: '#b250e8', use: 'Agendada/repetida' },
      { name: 'starred', value: '#ffc400', use: 'Favorita' },
      { name: 'slate', value: '#64718a', use: 'Neutro/contagem' },
    ],
  },
  {
    title: 'Hues text-safe (AA sobre branco)',
    note: 'Versões mais escuras que passam WCAG AA (4.5:1) em branco, para texto colorido como badges e datas.',
    tokens: [
      { name: 'inbox-ink', value: '#0a66c2', use: 'Links, botão primário, labels da marca' },
      { name: 'success-ink', value: '#15803d', use: 'Enviada, tudo pronto' },
      { name: 'danger-ink', value: '#c81e1e', use: 'Falhou, erros, destrutivo' },
      { name: 'warning (today-ink)', value: '#b45309', use: 'Pendente hoje, avisos em texto' },
      { name: 'upcoming-ink', value: '#8a3ab9', use: 'Agendada em texto' },
    ],
  },
]

export const TYPE_SCALE: { size: number; weight: number; leading: string; sample: string; use: string }[] = [
  { size: 30, weight: 600, leading: '1', sample: 'Início', use: 'Título da vista' },
  { size: 22, weight: 600, leading: '1.3', sample: 'Ritmo e limites', use: 'Título de sheet/modal' },
  { size: 17, weight: 600, leading: '1.4', sample: 'Nada por aqui', use: 'Título de estado vazio, input do palette (400)' },
  { size: 16, weight: 400, leading: '1.35', sample: 'Candidatar a Product Manager', use: 'Linhas da fila, itens da sidebar' },
  { size: 15, weight: 400, leading: '1.55', sample: 'Pesquisar vagas…', use: 'Pesquisa, notas, campos' },
  { size: 14, weight: 500, leading: '1.45', sample: 'Fila', use: 'Cabeçalhos, itens de menu, labels' },
  { size: 13, weight: 600, leading: '1.4', sample: '12 / 10 hoje', use: 'Labels de grupo, botões pequenos' },
  { size: 12.5, weight: 600, leading: '1.3', sample: 'há 2 min', use: 'Meta de linha: duração, lista' },
  { size: 12, weight: 600, leading: '1.3', sample: 'pendente', use: 'Chips, hints de menu, keycaps' },
]

export const SPACING = [2, 4, 6, 8, 10, 12, 13, 16, 18, 20, 24]

export const RADII: { name: string; value: string; use: string }[] = [
  { name: 'radius-field', value: '12px', use: 'Pesquisa e campos de texto' },
  { name: 'radius-item', value: '12px', use: 'Itens da sidebar' },
  { name: 'radius-panel', value: '18px', use: 'Cantos da sidebar, popovers' },
  { name: 'full', value: '9999px', use: 'Linhas, barras, chips, toasts' },
]

export const SHADOWS: { name: string; value: string; use: string }[] = [
  { name: 'shadow-row', value: 'var(--shadow-row)', use: 'Linhas da fila' },
  { name: 'shadow-pop', value: 'var(--shadow-pop)', use: 'Popovers, toasts, ghost de drag' },
  { name: 'shadow-panel', value: 'var(--shadow-panel)', use: 'Drawer, modal, sidebar mobile' },
]

export const DURATIONS: { name: string; ms: number; use: string }[] = [
  { name: 'duration-fast', ms: 150, use: 'Fills de hover, toques' },
  { name: 'duration-base', ms: 220, use: 'Mudanças de estado pequenas' },
  { name: 'duration-slow', ms: 450, use: 'Entradas (header, cartões)' },
  { name: 'duration-scene', ms: 900, use: 'Crossfade do fundo' },
]

export const EASINGS: { name: string; value: string; use: string }[] = [
  { name: 'ease-out-soft', value: 'cubic-bezier(0.22, 1, 0.36, 1)', use: 'Entradas' },
  { name: 'ease-in-out-sweep', value: 'cubic-bezier(0.65, 0, 0.35, 1)', use: 'Tick, risco de concluído' },
  { name: 'linear', value: 'linear', use: 'Spinner' },
]