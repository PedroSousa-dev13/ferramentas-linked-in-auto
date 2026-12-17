import { Link } from '../router'
import { getSnapshot, runPause, runResume, runStart, runStop } from '../lib/store'
import { statusLabelKey } from '../components/StatusBadge'
import { useT } from '../lib/i18n'
import { formatDuration, profileValue } from '../lib/format'
import { type Config, type Profile, type QueueItem } from '../lib/tauri'

const STEP_KEYS: Record<string, { label: string; hint: string }> = {
  PaisIdioma: { label: 'home.step.pais', hint: 'home.step.pais.hint' },
  DadosCv: { label: 'home.step.dados', hint: 'home.step.dados.hint' },
  Pesquisas: { label: 'home.step.pesquisas', hint: 'home.step.pesquisas.hint' },
  Respostas: { label: 'home.step.respostas', hint: 'home.step.respostas.hint' },
  Validacao: { label: 'home.step.validacao', hint: 'home.step.validacao.hint' },
}

function modeLabel(config: Config): { text: string; tone: string } {
  if (config.list_only) return { text: 'Apenas listar', tone: 'text-slate' }
  if (config.dry_run) return { text: 'Dry run ativo', tone: 'text-success-ink' }
  return { text: 'Envio real', tone: 'text-danger-ink' }
}

function Card({ children, className = '' }: { children: React.ReactNode; className?: string }) {
  return (
    <section className={`rounded-[18px] bg-paper/95 p-5 shadow-panel ${className}`}>{children}</section>
  )
}

/** Ecrã Início: hero, próximo passo, configuração, últimas vagas + coluna direita. */
export function HomeView() {
  const snap = getSnapshot()
  const t = useT()
  const app = snap.app
  const config = app?.config as Config | undefined
  const profile = app?.profile as Profile | undefined

  if (!app || !config) {
    return <div className="text-[14px] text-photo">{t('common.loading')}</div>
  }

  const today = app.today
  const limit = Number(config.max_applications_per_day ?? 0)
  const sent = Number(today.sent ?? 0)
  const pct = limit > 0 ? Math.min(100, Math.round((sent / limit) * 100)) : 0
  const modeTone = modeLabel(config)
  const mode = {
    text: config.list_only
      ? t('sidebar.mode.list_only')
      : config.dry_run
        ? t('sidebar.mode.dry_run')
        : t('sidebar.mode.live'),
    tone: modeTone.tone,
  }
  const firstName = profileValue(profile, ['first name', 'primeiro nome'])
  const steps = app.readiness?.steps ?? []
  const done = steps.filter((s) => s.done).length
  const next = steps.find((s) => !s.done)
  const recent: QueueItem[] = (app.queue ?? []).slice(0, 4)
  const maxBar = Math.max(1, ...app.week.map((b) => b.count))

  // CTA do próximo passo: rota do passo (o rótulo vem do dicionário no JSX).
  const stepRoute =
    next?.key === 'DadosCv'
      ? '/dados'
      : next?.key === 'Pesquisas'
        ? '/pesquisas'
        : next?.key === 'Respostas'
          ? '/respostas'
          : next?.key === 'Validacao'
            ? '/fila'
            : '/dados'

  return (
    <div className="grid grid-cols-[minmax(0,1fr)_312px] items-start gap-4">
      <div className="flex min-w-0 flex-col gap-4">
        {/* Hero: candidaturas hoje. */}
        <Card>
          <div className="flex items-start justify-between gap-3">
            <div>
              <div className="text-[12.5px] text-muted">{t('home.today')}</div>
              <div className="mt-1 text-[34px] font-semibold leading-none tracking-[-0.02em] tabular-nums text-ink">
                {sent} <span className="text-[16px] font-medium text-muted">/ {limit}</span>
              </div>
              <div className="mt-1.5 text-[12px] text-faint">
                {t('home.limit', {
                  limit,
                  mode: config.list_only
                    ? t('home.mode.list_only')
                    : config.dry_run
                      ? t('home.mode.dry_run')
                      : t('home.mode.live'),
                })}
              </div>
            </div>
            <span className={`inline-flex items-center gap-1.5 rounded-full border border-line px-2.5 py-1 text-[12px] font-semibold ${mode.tone}`}>
              <span className="size-1.5 rounded-full bg-current" />
              {mode.text}
            </span>
          </div>
          <div className="mt-4 h-2 overflow-hidden rounded-full bg-hover">
            <div className="h-full rounded-full bg-inbox transition-[width] duration-500" style={{ width: `${pct}%` }} />
          </div>
          <div className="mt-4 grid grid-cols-4 gap-2 border-t border-line pt-3">
            {[
              { k: t('home.stat.sent'), v: today.sent },
              { k: t('home.stat.dry_run'), v: today.dryRun },
              { k: t('home.stat.skipped'), v: today.skipped },
              { k: t('home.stat.needs'), v: today.needsAnswers },
            ].map((stat) => (
              <div key={stat.k} className="rounded-[10px] border border-line bg-hover p-2.5">
                <div className="text-[11px] uppercase tracking-[0.05em] text-faint">{stat.k}</div>
                <div className="mt-0.5 text-[18px] font-semibold tabular-nums text-ink">{stat.v}</div>
              </div>
            ))}
          </div>
        </Card>

        {/* Próximo passo. */}
        <Card>
          <div className="flex items-center justify-between gap-4">
            <div className="min-w-0">
              <h3 className="text-[15px] font-semibold text-ink">
                {next
                  ? steps.length - done === 1
                    ? t('home.missing', { n: 1 })
                    : t('home.missing_plural', { n: steps.length - done })
                  : t('home.ready')}
              </h3>
              <p className="mt-1 max-w-[52ch] text-[13px] leading-relaxed text-muted">
                {next ? t(STEP_KEYS[next.key]?.hint ?? STEP_KEYS[next.key]?.label ?? next.key) : t('home.ready.body', { total: steps.length })}
              </p>
            </div>
            <div className="flex shrink-0 gap-2">
              <Link
                to="/fila"
                className="rounded-[10px] border border-line bg-paper px-3.5 py-2 text-[13px] font-semibold text-ink no-underline hover:bg-hover"
              >
                {t('home.open_queue')}
              </Link>
              {next ? (
                <Link
                  to={stepRoute}
                  onClick={(event) => {
                    if (next.key === 'PaisIdioma') {
                      event.preventDefault()
                      window.dispatchEvent(new CustomEvent('laa:open-locale'))
                    } else if (next.key === 'Validacao') {
                      event.preventDefault()
                      window.dispatchEvent(new CustomEvent('laa:validate'))
                    }
                  }}
                  className="rounded-[10px] bg-inbox px-3.5 py-2 text-[13px] font-semibold text-white no-underline"
                  >
                    {next?.key === 'PaisIdioma' ? t('shell.locale') : next?.key === 'Validacao' ? t('shell.validate') : t('home.continue')}
                  </Link>
              ) : (
                <button
                  type="button"
                  onClick={() => void runStart()}
                  disabled={snap.running}
                  className="rounded-[10px] bg-inbox px-3.5 py-2 text-[13px] font-semibold text-white disabled:opacity-50"
                >
                  {t('shell.start')}
                </button>
              )}
            </div>
          </div>
        </Card>

        {/* Configuração. */}
        <div>
          <h3 className="mb-2 text-[14px] font-medium text-ink">{t('home.setup')}</h3>
          <div className="grid grid-cols-3 gap-3">
            {[
              { key: 'DadosCv', titleKey: 'home.setup.dados', detailKey: 'home.setup.dados.detail', to: '/dados' },
              { key: 'Pesquisas', titleKey: 'home.setup.pesquisas', detailKey: 'home.setup.pesquisas.detail', to: '/pesquisas' },
              { key: 'Respostas', titleKey: 'home.setup.respostas', detailKey: 'home.setup.respostas.detail', to: '/respostas' },
            ].map((item) => {
              const step = steps.find((s) => s.key === item.key)
              const ready = step?.done ?? false
              return (
                <Link
                  key={item.key}
                  to={item.to}
                  className="rounded-[12px] border border-line bg-paper/95 p-3.5 no-underline transition-colors duration-150 hover:border-line-strong"
                >
                  <div className="flex items-center justify-between">
                    <span className="text-[13px] font-semibold text-ink">{t(item.titleKey)}</span>
                    <span className={`inline-flex items-center gap-1 rounded-full border px-2 py-0.5 text-[11px] font-semibold ${ready ? 'border-success/40 text-success-ink' : 'border-today/40 text-today-ink'}`}>
                      <span className="size-1.5 rounded-full bg-current" />
                      {ready ? t('home.setup.ready') : t('home.setup.missing')}
                    </span>
                  </div>
                  <p className="mt-1 text-[12px] text-muted">{t(item.detailKey)}</p>
                </Link>
              )
            })}
          </div>
        </div>

        {/* Últimas vagas. */}
        <div>
          <div className="mb-2 flex items-center justify-between">
            <h3 className="text-[14px] font-medium text-ink">{t('home.latest')}</h3>
            <Link to="/fila" className="text-[12.5px] text-inbox-ink no-underline hover:underline">
              {t('home.open_queue')} →
            </Link>
          </div>
          {recent.length === 0 ? (
            <Card className="text-[13px] text-muted">
              {t('home.latest.empty')}
            </Card>
          ) : (
            <Card className="!p-0">
              <div className="divide-y divide-line">
                {recent.map((item) => (
                  <Link
                    key={item.record.timestamp + item.record.job_id}
                    to="/fila"
                    className="flex items-center gap-3 px-4 py-2.5 no-underline hover:bg-hover"
                  >
                    <div className="min-w-0 flex-1">
                      <div className="truncate text-[13px] font-semibold text-ink">{item.record.title || '(sem título)'}</div>
                      <div className="truncate text-[12px] text-muted">
                        {[item.record.company, item.record.location].filter(Boolean).join(' · ')}
                      </div>
                    </div>
                    <span className="text-[11.5px] text-faint tabular-nums">{t(statusLabelKey(item.status))}</span>
                    <span className="w-[52px] text-right text-[11.5px] text-faint tabular-nums">{formatDuration(item.record.duration_ms)}</span>
                  </Link>
                ))}
              </div>
            </Card>
          )}
        </div>
      </div>

      {/* Coluna direita contextual. */}
      <div className="flex flex-col gap-4">
        <Card>
          <h3 className="text-[14px] font-medium text-ink">{t('home.aside.session')}</h3>
          <div className={`mt-2 inline-flex items-center gap-1.5 rounded-full border border-line px-2.5 py-1 text-[12px] font-semibold ${mode.tone}`}>
            <span className="size-1.5 rounded-full bg-current" />
            {mode.text}
          </div>
          <p className="mt-2 text-[12px] text-muted">
            {snap.running ? snap.runStatus : t('home.aside.idle')}
          </p>
          <div className="mt-3 flex gap-2">
            {snap.running ? (
              <>
                <button type="button" onClick={() => void runPause()} className="flex-1 rounded-[10px] border border-line bg-paper py-2 text-[12.5px] font-semibold text-ink hover:bg-hover">
                  {t('shell.pause')}
                </button>
                <button type="button" onClick={() => void runStop()} className="flex-1 rounded-[10px] border border-line bg-paper py-2 text-[12.5px] font-semibold text-danger-ink hover:bg-hover">
                  {t('shell.stop')}
                </button>
              </>
            ) : (
              <button type="button" onClick={() => void runStart()} className="flex-1 rounded-[10px] bg-inbox py-2 text-[12.5px] font-semibold text-white">
                {t('shell.start')}
              </button>
            )}
          </div>
          {snap.running && snap.runStatus === 'Pausado' && (
            <button type="button" onClick={() => void runResume()} className="mt-2 w-full rounded-[10px] border border-line bg-paper py-2 text-[12.5px] font-semibold text-ink hover:bg-hover">
              {t('shell.resume')}
            </button>
          )}
          {firstName && <p className="mt-3 text-[12.5px] text-muted">{t('home.aside.who', { name: firstName })}</p>}
        </Card>

        <Card>
          <div className="flex items-center justify-between">
            <h3 className="text-[14px] font-medium text-ink">{t('home.aside.pending')}</h3>
            <Link to="/pendentes" className="text-[12.5px] text-inbox-ink no-underline hover:underline">
              Abrir →
            </Link>
          </div>
          <p className="mt-2 text-[26px] font-semibold leading-none tabular-nums text-ink">{app.pending.count}</p>
          <p className="mt-1 text-[12px] text-muted">{t('home.aside.pending.count', { n: app.pending.count })}</p>
        </Card>

        <Card>
          <h3 className="text-[14px] font-medium text-ink">{t('home.aside.activity')}</h3>
          <div className="mt-3 flex h-[76px] items-end gap-1.5">
            {app.week.map((bar) => (
              <div key={bar.day} className="flex min-w-0 flex-1 flex-col items-center gap-1">
                <div
                  className={`w-full max-w-[22px] rounded-[3px_3px_0_0] ${bar.count > 0 ? 'bg-inbox' : 'bg-line'}`}
                  style={{ height: `${Math.max(3, (bar.count / maxBar) * 58)}px` }}
                  title={`${bar.day}: ${bar.count}`}
                />
                <span className="text-[10.5px] text-faint">{bar.label}</span>
              </div>
            ))}
          </div>
        </Card>
      </div>
    </div>
  )
}