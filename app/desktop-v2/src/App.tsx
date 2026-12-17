import {
  BarChart3,
  Clock,
  History,
  Home,
  ListTodo,
  MessageSquare,
  Search,
  User,
} from 'lucide-react'
import { useEffect, useState, useSyncExternalStore } from 'react'

import { HomeView } from './app/HomeView'
import { AnswersView } from './app/AnswersView'
import { DataView } from './app/DataView'
import { HistoryView } from './app/HistoryView'
import { LocaleSheet } from './app/LocaleSheet'
import { PaceSheet } from './app/PaceSheet'
import { QueueView } from './app/QueueView'
import { PendingView } from './app/PendingView'
import { SearchesView } from './app/SearchesView'
import { StatsView } from './app/StatsView'
import { CommandPalette } from './components/CommandPalette'
import { Scenery } from './components/Scenery'
import { Toast } from './components/Toast'
import { APP_NAME, APP_VERSION, NAV, TOS_WARNING_KEY } from './data'
import { getSnapshot, init, runPause, runResume, runStart, runStop, subscribe, toast } from './lib/store'
import { useT } from './lib/i18n'
import { api } from './lib/tauri'
import { Link, usePath } from './router'

const ICONS: Record<string, React.ComponentType<{ size?: number; strokeWidth?: number }>> = {
  inicio: Home,
  fila: ListTodo,
  pendentes: Clock,
  dados: User,
  pesquisas: Search,
  respostas: MessageSquare,
  estatisticas: BarChart3,
  historico: History,
}

function Placeholder({ title, blurb }: { title: string; blurb: string }) {
  return (
    <div className="frost max-w-[520px] rounded-[18px] p-6 shadow-panel">
      <h2 className="text-[17px] font-semibold text-ink">{title}</h2>
      <p className="mt-1.5 text-[13px] leading-relaxed text-muted">{blurb}</p>
    </div>
  )
}

/** Shell da UI v2: sidebar plana + header + vistas. */
export function App() {
  const path = usePath().replace(/\/+$/, '') || '/'
  const snap = useSyncExternalStore(subscribe, getSnapshot)
  const t = useT()
  const current = NAV.find((n) => n.to === path) ?? NAV[0]
  const [paceOpen, setPaceOpen] = useState(false)
  const [localeOpen, setLocaleOpen] = useState(false)
  const [paletteOpen, setPaletteOpen] = useState(false)

  useEffect(() => {
    init()
  }, [])

  // Ctrl+K: command palette.
  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === 'k') {
        event.preventDefault()
        setPaletteOpen((open) => !open)
      }
    }
    window.addEventListener('keydown', onKey)
    return () => window.removeEventListener('keydown', onKey)
  }, [])

  // Eventes das vistas (CTA do Início).
  useEffect(() => {
    const openLocale = () => setLocaleOpen(true)
    const runValidate = () => {
      void api.validate().then((report) =>
        toast(
          report.ok
            ? t('toast.validate.ok')
            : t('toast.validate.fail', { error: report.errors[0] ?? '' }),
        ),
      )
    }
    window.addEventListener('laa:open-locale', openLocale)
    window.addEventListener('laa:validate', runValidate)
    return () => {
      window.removeEventListener('laa:open-locale', openLocale)
      window.removeEventListener('laa:validate', runValidate)
    }
  }, [])

  // Ctrl+Enter: iniciar/parar a automação (como no egui).
  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      if (event.ctrlKey && event.key === 'Enter') {
        event.preventDefault()
        if (snap.running) void runStop()
        else void runStart()
      }
    }
    window.addEventListener('keydown', onKey)
    return () => window.removeEventListener('keydown', onKey)
  }, [snap.running])

  const firstName =
    (snap.app?.profile as { answers?: { matches?: string[]; value?: string }[] } | undefined)
      ?.answers?.find((a) =>
        (a.matches ?? []).some((m) => ['first name', 'primeiro nome'].includes(m.toLowerCase())),
      )?.value ?? ''

  const view = (() => {
    switch (path) {
      case '/':
        return <HomeView />
      case '/fila':
        return <QueueView />
      case '/pendentes':
        return <PendingView />
      case '/dados':
        return <DataView />
      case '/pesquisas':
        return <SearchesView />
      case '/respostas':
        return <AnswersView />
      case '/estatisticas':
        return <StatsView />
      case '/historico':
        return <HistoryView />
      default:
        return <Placeholder title="Página não encontrada" blurb="Volta ao Início." />
    }
  })()

  return (
    <div className="relative flex h-dvh overflow-hidden">
      <Scenery scene={snap.scene} />

      <div className="relative flex h-full min-h-0 w-full">
        {/* Sidebar. */}
        <aside aria-label="Navegação" className="frost z-20 mt-3 shrink-0 rounded-tr-[18px] shadow-panel">
          <div className="flex h-full w-[232px] flex-col p-3">
            <div className="flex items-center gap-2.5 px-1.5 pb-4 pt-1">
              <span className="grid size-[30px] shrink-0 place-items-center rounded-[8px] bg-inbox text-[13px] font-bold tracking-[-0.5px] text-white">
                in
              </span>
              <span className="min-w-0">
                <span className="block truncate text-[13px] font-semibold leading-tight text-ink">{APP_NAME}</span>
                <span className="block text-[11px] leading-tight text-faint">v{APP_VERSION} · UI v2 (P2)</span>
              </span>
            </div>

            <nav className="min-h-0 flex-1 overflow-y-auto scrollbar-none">
              <ul className="space-y-0.5">
                {NAV.map((item) => {
                  const Icon = ICONS[item.id] ?? Home
                  const active = item.id === current.id
                  return (
                    <li key={item.id}>
                      <Link
                        to={item.to}
                        className={`flex items-center gap-2.5 rounded-[12px] px-2.5 py-[7px] text-[13.5px] no-underline ${
                          active ? 'bg-inbox font-semibold text-white' : 'text-ink-2 hover:bg-hover'
                        }`}
                      >
                        <Icon size={16} strokeWidth={1.8} />
                        {t(item.labelKey)}
                      </Link>
                    </li>
                  )
                })}
              </ul>
            </nav>

            <div className="mt-3 space-y-2 border-t border-line pt-3">
              <div className="rounded-[12px] border border-line bg-paper/80 p-2.5">
                <div className="text-[12.5px] font-semibold text-ink">{t('sidebar.pace')}</div>
                <div className="mt-1 flex items-center gap-1.5 text-[12px] font-semibold text-success-ink">
                  <span className="size-1.5 rounded-full bg-success" />
                  {snap.app?.config?.list_only
                    ? t('sidebar.mode.list_only')
                    : snap.app?.config?.dry_run
                      ? t('sidebar.mode.dry_run')
                      : t('sidebar.mode.live')}
                </div>
                <div className="mt-1 flex justify-between text-[12px] text-muted">
                  <span>{t('sidebar.today')}</span>
                  <b className="font-semibold tabular-nums text-ink">
                    {snap.app?.today.sent ?? 0} / {Number(snap.app?.config?.max_applications_per_day ?? 0)}
                  </b>
                </div>
                <div className="mt-1 text-[10.5px] leading-snug text-faint">{t(TOS_WARNING_KEY)}</div>
              </div>
              <Link
                to="/styleguide"
                className="flex items-center justify-center gap-2 rounded-[10px] border border-line bg-paper/80 py-2 text-[12.5px] font-medium text-ink no-underline"
              >
                {t('sidebar.styleguide')}
              </Link>
            </div>
          </div>
        </aside>

        {/* Main. */}
        <main className="relative z-10 flex min-w-0 flex-1 flex-col">
          <header className="flex items-center gap-3 px-6 pb-3 pt-5">
            <div className="min-w-0">
              <h1 className="truncate text-[30px] font-semibold leading-none tracking-[-0.01em] text-photo">
                {path === '/' && firstName ? t('home.greeting', { name: firstName }) : t(current.labelKey)}
              </h1>
              <p className="mt-1 truncate text-[12.5px] text-photo">
                {current.id === 'inicio'
                  ? t('home.subtitle')
                  : current.id === 'fila'
                    ? t('queue.subtitle')
                    : ''}
              </p>
            </div>
            <div className="ml-auto flex items-center gap-2">
              <span className="inline-flex items-center gap-1.5 rounded-full border border-white/40 bg-paper/70 px-2.5 py-1 text-[12px] font-medium text-muted backdrop-blur">
                <span className={`size-1.5 rounded-full ${snap.running ? 'bg-success' : 'bg-faint'}`} />
                {snap.running ? snap.runStatus : t('shell.idle')}
              </span>
              <button
                type="button"
                onClick={async () => {
                  const report = await api.validate()
                  toast(report.ok ? t('toast.validate.ok') : t('toast.validate.fail', { error: report.errors[0] ?? '' }))
                }}
                className="rounded-[10px] border border-white/50 bg-paper/80 px-3 py-2 text-[12.5px] font-semibold text-ink backdrop-blur hover:bg-paper"
              >
                {t('shell.validate')}
              </button>
              <button
                type="button"
                onClick={() => setPaceOpen(true)}
                className="rounded-[10px] border border-white/50 bg-paper/80 px-3 py-2 text-[12.5px] font-semibold text-ink backdrop-blur hover:bg-paper"
              >
                {t('shell.pace')}
              </button>
              <button
                type="button"
                onClick={() => setLocaleOpen(true)}
                className="rounded-[10px] border border-white/50 bg-paper/80 px-3 py-2 text-[12.5px] font-semibold text-ink backdrop-blur hover:bg-paper"
              >
                {t('shell.locale')}
              </button>
              <button
                type="button"
                onClick={() => setPaletteOpen(true)}
                className="rounded-full border border-white/50 bg-paper/80 px-2.5 py-2 text-[12px] font-semibold text-muted backdrop-blur hover:bg-paper"
                title="Command palette (Ctrl+K)"
              >
                ⌘K
              </button>
              {snap.running ? (
                <>
                  <button
                    type="button"
                    onClick={() => (snap.runStatus === 'Pausado' ? void runResume() : void runPause())}
                    className="rounded-[10px] border border-white/50 bg-paper/80 px-3 py-2 text-[12.5px] font-semibold text-ink backdrop-blur hover:bg-paper"
                  >
                    {snap.runStatus === 'Pausado' ? t('shell.resume') : t('shell.pause')}
                  </button>
                  <button
                    type="button"
                    onClick={() => void runStop()}
                    className="rounded-[10px] bg-danger px-3 py-2 text-[12.5px] font-semibold text-white"
                  >
                    {t('shell.stop')}
                  </button>
                </>
              ) : (
                <button
                  type="button"
                  onClick={() => void runStart()}
                  className="rounded-[10px] bg-inbox px-3.5 py-2 text-[12.5px] font-semibold text-white"
                >
                  {t('shell.start')}
                </button>
              )}
            </div>
          </header>

          <div className="min-h-0 flex-1 overflow-y-auto px-6 pb-10">{view}</div>
        </main>
      </div>

      <Toast toast={snap.toast} />
      <PaceSheet open={paceOpen} onClose={() => setPaceOpen(false)} />
      <LocaleSheet open={localeOpen} onClose={() => setLocaleOpen(false)} />
      <CommandPalette open={paletteOpen} onClose={() => setPaletteOpen(false)} />
    </div>
  )
}