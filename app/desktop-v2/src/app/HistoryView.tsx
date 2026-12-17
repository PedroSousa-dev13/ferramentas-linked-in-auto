import { useEffect, useState } from 'react'

import { toast } from '../lib/store'
import { api, type HistoryResponse } from '../lib/tauri'
import { StatusBadge } from '../components/StatusBadge'
import { useT } from '../lib/i18n'
import { formatDuration } from '../lib/format'

function statusOf(record: { status: string }): 'Sent' | 'DryRun' | 'Listed' | 'NeedsAnswers' | 'Skipped' | 'Failed' {
  switch (record.status) {
    case 'SENT':
      return 'Sent'
    case 'DRY_RUN':
      return 'DryRun'
    case 'LISTED':
      return 'Listed'
    case 'NEEDS_ANSWERS':
      return 'NeedsAnswers'
    case 'FAILED':
      return 'Failed'
    default:
      return 'Skipped'
  }
}

/** Ecrã Histórico: execuções agrupadas por dia, com exportação. */
export function HistoryView() {
  const [data, setData] = useState<HistoryResponse | null>(null)
  const t = useT()

  useEffect(() => {
    void api
      .history()
      .then(setData)
      .catch((error) => toast(String(error)))
  }, [])

  if (!data) return <div className="text-[14px] text-photo">{t('common.loading')}</div>

  return (
    <div className="grid max-w-[960px] grid-cols-[repeat(auto-fill,minmax(420px,1fr))] items-start gap-3">
      {data.days.map((group) => (
        <section key={group.day} className="rounded-[18px] bg-paper/95 shadow-panel">
          <div className="flex items-center justify-between border-b border-line px-5 py-2.5">
            <h2 className="text-[14px] font-semibold text-ink">
              {group.day} <span className="font-normal text-muted">· {t('historico.records', { n: group.records.length })}</span>
            </h2>
            <div className="flex gap-2">
              <button
                type="button"
                onClick={() =>
                  void api
                    .exportDay(group.day)
                    .then((path) => toast(`CSV exportado: ${path}`))
                    .catch((error) => toast(String(error)))
                }
                className="rounded-[8px] border border-line bg-paper px-2.5 py-1 text-[12px] font-semibold text-ink hover:bg-hover"
              >
                CSV
              </button>
              <button
                type="button"
                onClick={() =>
                  void api
                    .exportDay(`${group.day}.json`)
                    .then((path) => toast(`JSON exportado: ${path}`))
                    .catch((error) => toast(String(error)))
                }
                className="rounded-[8px] border border-line bg-paper px-2.5 py-1 text-[12px] font-semibold text-ink hover:bg-hover"
              >
                JSON
              </button>
            </div>
          </div>
          <ul className="divide-y divide-line">
            {group.records.map((record) => (
              <li key={`${record.timestamp}-${record.job_id}`} className="flex items-center gap-3 px-5 py-2">
                <span className="w-[52px] shrink-0 font-mono text-[11.5px] text-faint">
                  {record.timestamp.slice(11, 16)}
                </span>
                <div className="min-w-0 flex-1">
                  <div className="truncate text-[13px] font-semibold text-ink">{record.title || '(sem título)'}</div>
                  <div className="truncate text-[11.5px] text-muted">{[record.company, record.location].filter(Boolean).join(' · ')}</div>
                </div>
                <StatusBadge status={statusOf(record)} />
                <span className="w-[56px] text-right text-[11.5px] tabular-nums text-faint">{formatDuration(record.duration_ms)}</span>
              </li>
            ))}
          </ul>
        </section>
      ))}
      {data.days.length === 0 && (
        <div className="rounded-[18px] bg-paper/95 p-6 text-[13px] text-muted shadow-panel">
          {t('historico.empty')}
        </div>
      )}
    </div>
  )
}