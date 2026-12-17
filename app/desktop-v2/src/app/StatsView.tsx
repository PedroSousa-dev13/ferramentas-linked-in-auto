import { useEffect, useState } from 'react'

import { api, type Stats } from '../lib/tauri'
import { getSnapshot, toast } from '../lib/store'
import { useT } from '../lib/i18n'

/** Ecrã Estatísticas: totais, taxa de sucesso, atividade e exclusões. */
export function StatsView() {
  const [stats, setStats] = useState<Stats | null>(null)
  const snap = getSnapshot()
  const t = useT()

  useEffect(() => {
    void api
      .stats()
      .then(setStats)
      .catch((error) => toast(String(error)))
  }, [])

  if (!stats) return <div className="text-[14px] text-photo">{t('common.loading')}</div>

  const cards = [
    { k: t('stats.total'), v: stats.total },
    { k: t('status.sent'), v: stats.sent, tone: 'text-success-ink' },
    { k: t('status.dry_run'), v: stats.dry_run },
    { k: t('status.listed'), v: stats.listed },
    { k: t('status.needs'), v: stats.needs_answers, tone: 'text-today-ink' },
    { k: t('status.failed'), v: stats.failed, tone: 'text-danger-ink' },
  ]

  const week = snap.app?.week ?? []
  const maxBar = Math.max(1, ...week.map((b) => b.count))

  return (
    <div className="grid max-w-[960px] grid-cols-[minmax(0,1fr)_320px] items-start gap-4">
      {/* Coluna principal: resumo + atividade. */}
      <div className="flex min-w-0 flex-col gap-4">
        <section className="rounded-[18px] bg-paper/95 p-5 shadow-panel">
          <h2 className="mb-3 text-[15px] font-semibold text-ink">{t('stats.summary')}</h2>
          <div className="grid grid-cols-3 gap-3">
            {cards.map((card) => (
              <div key={card.k} className="rounded-[12px] border border-line bg-hover p-3.5">
                <div className="text-[11px] uppercase tracking-[0.05em] text-faint">{card.k}</div>
                <div className={`mt-1 text-[26px] font-semibold leading-none tabular-nums ${card.tone ?? 'text-ink'}`}>{card.v}</div>
              </div>
            ))}
          </div>
          <div className="mt-5 flex items-center gap-3 border-t border-line pt-4">
            <span className="text-[13px] text-muted">{t('stats.rate')}</span>
            <div className="h-2.5 flex-1 overflow-hidden rounded-full bg-hover">
              <div className="h-full rounded-full bg-success transition-[width] duration-500" style={{ width: `${Math.round(stats.success_rate * 100)}%` }} />
            </div>
            <b className="text-[15px] font-semibold tabular-nums text-ink">{Math.round(stats.success_rate * 100)}%</b>
          </div>
        </section>

        <section className="rounded-[18px] bg-paper/95 p-5 shadow-panel">
          <h2 className="mb-3 text-[15px] font-semibold text-ink">{t('home.aside.activity')}</h2>
          {week.length === 0 ? (
            <p className="text-[13px] text-muted">{t('stats.activity.empty')}</p>
          ) : (
            <div className="flex h-[120px] items-end gap-2">
              {week.map((bar) => (
                <div key={bar.day} className="flex min-w-0 flex-1 flex-col items-center gap-1.5">
                  <span className="text-[11px] font-semibold tabular-nums text-muted">{bar.count}</span>
                  <div
                    className={`w-full max-w-[34px] rounded-[4px_4px_0_0] ${bar.count > 0 ? 'bg-inbox' : 'bg-line'}`}
                    style={{ height: `${Math.max(4, (bar.count / maxBar) * 74)}px` }}
                    title={`${bar.day}: ${bar.count}`}
                  />
                  <span className="text-[10.5px] text-faint">{bar.label}</span>
                </div>
              ))}
            </div>
          )}
        </section>
      </div>

      {/* Coluna lateral: exclusões. */}
      <section className="rounded-[18px] bg-paper/95 p-5 shadow-panel">
        <h2 className="mb-3 text-[15px] font-semibold text-ink">{t('stats.skipped', { n: stats.skipped_total })}</h2>
        <ul className="divide-y divide-line">
          {Object.entries(stats.skipped).map(([reason, count]) => (
            <li key={reason} className="flex items-center justify-between gap-2 py-2 text-[13px]">
              <span className="min-w-0 truncate font-mono text-[12px] text-muted" title={reason}>{reason}</span>
              <b className="tabular-nums text-ink">{count}</b>
            </li>
          ))}
          {Object.keys(stats.skipped).length === 0 && (
            <li className="py-2 text-[12.5px] text-muted">{t('stats.skipped.empty')}</li>
          )}
        </ul>
      </section>
    </div>
  )
}