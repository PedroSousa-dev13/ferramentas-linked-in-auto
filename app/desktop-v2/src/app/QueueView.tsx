import { useEffect, useMemo, useRef, useState } from 'react'

import { FilterChips } from '../components/FilterChips'
import { StatusBadge } from '../components/StatusBadge'
import { Drawer } from '../components/Drawer'
import { getSnapshot, queueAction, toast } from '../lib/store'
import { api, type QueueItem, type QueueResponse } from '../lib/tauri'
import { useT } from '../lib/i18n'
import { formatDuration } from '../lib/format'

/** Fila operacional: filtros, tabela densa, consola live e inspetor. */
export function QueueView() {
  const snap = getSnapshot()
  const t = useT()
  const [filter, setFilter] = useState('all')
  const [query, setQuery] = useState('')
  const [data, setData] = useState<QueueResponse>({ items: [], counts: {} })
  const [selected, setSelected] = useState<string | null>(null)

  // Pesquisa com debuto curto; a filtragem profunda vive no core.
  useEffect(() => {
    let alive = true
    const timer = window.setTimeout(() => {
      void api
        .queueList(filter, query.trim())
        .then((result) => alive && setData(result))
        .catch((error) => alive && toast(String(error)))
    }, 180)
    return () => {
      alive = false
      window.clearTimeout(timer)
    }
  }, [filter, query, snap.app])

  const items = data.items
  const selectedItem = useMemo(
    () => items.find((item) => itemId(item) === selected) ?? null,
    [items, selected],
  )
  const searchRef = useRef<HTMLInputElement>(null)

  // Atalhos: J/K (ou ↑/↓) movem a seleção; `/` foca a pesquisa (como no egui).
  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      const el = event.target as HTMLElement | null
      if (el && el.closest('input, textarea, [contenteditable="true"]')) return
      if (event.altKey || event.metaKey || event.ctrlKey) return
      if (event.key === '/') {
        event.preventDefault()
        searchRef.current?.focus()
        return
      }
      if (items.length === 0) return
      if (event.key === 'j' || event.key === 'ArrowDown') {
        event.preventDefault()
        setSelected((current) => neighborId(items, current, 1))
      } else if (event.key === 'k' || event.key === 'ArrowUp') {
        event.preventDefault()
        setSelected((current) => neighborId(items, current, -1))
      }
    }
    window.addEventListener('keydown', onKey)
    return () => window.removeEventListener('keydown', onKey)
  }, [items])

  return (
    <div className="flex h-full min-h-0 flex-col gap-3">
      <div className="flex flex-wrap items-center gap-3">
        <FilterChips value={filter} counts={data.counts} onChange={setFilter} />
        <input
          ref={searchRef}
          value={query}
          onChange={(event) => setQuery(event.target.value)}
          placeholder={t('queue.search')}
          className="ml-auto w-[260px] rounded-[12px] border border-line bg-paper/85 px-3 py-1.5 text-[13px] text-ink outline-none placeholder:text-faint focus:border-inbox"
        />
      </div>

      <div className="flex min-h-0 flex-1 gap-3">
        {/* Tabela + consola. */}
        <div className="flex min-w-0 flex-1 flex-col gap-3">
          <div className="frost min-h-0 flex-1 overflow-y-auto rounded-[18px] px-4 shadow-panel">
            {items.length === 0 ? (
              <p className="py-8 text-center text-[13px] text-muted">
                {t('queue.empty')}
              </p>
            ) : (
              <table className="w-full border-collapse text-left">
                <thead>
                  <tr className="sticky top-0 bg-paper/95 text-[11px] uppercase tracking-[0.06em] text-muted backdrop-blur">
                    <th className="py-2 pr-3 font-semibold">{t('queue.col.job')}</th>
                    <th className="py-2 pr-3 font-semibold">{t('queue.col.company')}</th>
                    <th className="py-2 pr-3 font-semibold">{t('queue.col.location')}</th>
                    <th className="py-2 pr-3 font-semibold">{t('queue.col.status')}</th>
                    <th className="py-2 text-right font-semibold">{t('queue.col.duration')}</th>
                  </tr>
                </thead>
                <tbody>
                  {items.map((item) => {
                    const id = itemId(item)
                    const active = id === selected
                    return (
                      <tr
                        key={id}
                        onClick={() => setSelected(active ? null : id)}
                        className={`cursor-pointer border-t border-line text-[13px] ${active ? 'bg-active' : 'hover:bg-hover'}`}
                      >
                        <td className="max-w-[280px] truncate py-2 pr-3 font-semibold text-ink">
                          {item.record.title || '(sem título)'}
                        </td>
                        <td className="max-w-[160px] truncate py-2 pr-3 text-ink-2">{item.record.company}</td>
                        <td className="max-w-[140px] truncate py-2 pr-3 text-muted">{item.record.location}</td>
                        <td className="py-2 pr-3">
                          <StatusBadge status={item.status} />
                        </td>
                        <td className="py-2 text-right text-[11.5px] tabular-nums text-faint">
                          {formatDuration(item.record.duration_ms)}
                        </td>
                      </tr>
                    )
                  })}
                </tbody>
              </table>
            )}
          </div>

          {/* Consola live (eventos `log` do runner). */}
          <div className="frost h-[168px] shrink-0 overflow-y-auto rounded-[18px] p-3 shadow-panel">
            <div className="mb-1.5 text-[11px] font-semibold uppercase tracking-[0.06em] text-muted">
              {t('queue.console', { status: snap.runStatus })}
            </div>
            <pre className="font-mono text-[11.5px] leading-relaxed whitespace-pre-wrap text-ink-2">
              {snap.logs.length === 0 ? t('queue.console.empty') : snap.logs.join('\n')}
            </pre>
          </div>
        </div>

        {/* Inspetor. */}
        <Drawer open={selectedItem !== null} title={t('queue.inspector')} onClose={() => setSelected(null)}>
          {selectedItem && (
            <div className="flex flex-col gap-3">
              <div>
                <h3 className="text-[15px] font-semibold text-ink">{selectedItem.record.title || '(sem título)'}</h3>
                <p className="mt-0.5 text-[12.5px] text-muted">
                  {[selectedItem.record.company, selectedItem.record.location].filter(Boolean).join(' · ')}
                </p>
              </div>
              <dl className="space-y-1 text-[12.5px]">
                <Row label={t('queue.inspector.status')} value={<StatusBadge status={selectedItem.status} />} />
                <Row label={t('queue.inspector.day')} value={selectedItem.record.timestamp.slice(0, 10)} />
                <Row label={t('queue.inspector.duration')} value={formatDuration(selectedItem.record.duration_ms)} />
                {selectedItem.record.note && <Row label={t('queue.inspector.note')} value={selectedItem.record.note} />}
              </dl>
              <div className="flex flex-col gap-2">
                <a
                  href={selectedItem.record.url}
                  onClick={(event) => {
                    event.preventDefault()
                    void api.openJob(selectedItem.record.url)
                  }}
                  className="rounded-[10px] border border-line bg-paper py-2 text-center text-[12.5px] font-semibold text-ink no-underline hover:bg-hover"
                >
                  {t('queue.inspector.open')}
                </a>
                {(
                  [
                    { action: 'applied', labelKey: 'queue.inspector.applied' },
                    { action: 'pending', labelKey: 'queue.inspector.pending' },
                    { action: 'failed', labelKey: 'queue.inspector.failed' },
                  ] as const
                ).map((item) => (
                  <button
                    key={item.action}
                    type="button"
                    onClick={() => {
                      void queueAction(itemId(selectedItem), item.action)
                      setSelected(null)
                    }}
                    className="rounded-[10px] border border-line bg-paper py-2 text-[12.5px] font-semibold text-ink hover:bg-hover"
                  >
                    {t(item.labelKey)}
                  </button>
                ))}
                <button
                  type="button"
                  onClick={() => {
                    void queueAction(itemId(selectedItem), 'delete')
                    setSelected(null)
                  }}
                  className="rounded-[10px] border border-danger/40 bg-paper py-2 text-[12.5px] font-semibold text-danger-ink hover:bg-hover"
                >
                  {t('queue.inspector.delete')}
                </button>
              </div>
            </div>
          )}
        </Drawer>
      </div>
    </div>
  )
}

function Row({ label, value }: { label: string; value: React.ReactNode }) {
  return (
    <div className="flex justify-between gap-3 border-b border-line pb-1 last:border-0">
      <dt className="text-muted">{label}</dt>
      <dd className="text-right font-medium text-ink">{value}</dd>
    </div>
  )
}

function itemId(item: QueueItem): string {
  return `${item.record.timestamp}:${item.record.job_id}`
}

/** Id do vizinho na lista (1 = seguinte, -1 = anterior), com clamp. */
function neighborId(items: QueueItem[], current: string | null, delta: 1 | -1): string | null {
  if (items.length === 0) return null
  const index = items.findIndex((item) => itemId(item) === current)
  if (index === -1) return itemId(items[0])
  const next = Math.min(items.length - 1, Math.max(0, index + delta))
  return itemId(items[next])
}