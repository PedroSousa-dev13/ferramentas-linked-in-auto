export const APP_NAME = 'LinkedIn Auto Apply'
export const APP_VERSION = '0.1.0'

export type NavItem = { id: string; labelKey: string; to: string }

/**
 * Navegação plana com ícones — a ADR-11 rejeitou o agrupamento
 * "Operar/Configurar/Acompanhar" do mockup escuro.
 */
export const NAV: NavItem[] = [
  { id: 'inicio', labelKey: 'nav.inicio', to: '/' },
  { id: 'fila', labelKey: 'nav.fila', to: '/fila' },
  { id: 'pendentes', labelKey: 'nav.pendentes', to: '/pendentes' },
  { id: 'dados', labelKey: 'nav.dados', to: '/dados' },
  { id: 'pesquisas', labelKey: 'nav.pesquisas', to: '/pesquisas' },
  { id: 'respostas', labelKey: 'nav.respostas', to: '/respostas' },
  { id: 'estatisticas', labelKey: 'nav.estatisticas', to: '/estatisticas' },
  { id: 'historico', labelKey: 'nav.historico', to: '/historico' },
]

/** Aviso ToS do LinkedIn — mostrado no rodapé da sidebar (chave i18n). */
export const TOS_WARNING_KEY = 'tos.warning'