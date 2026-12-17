import { useT } from '../lib/i18n'

export type FilterDef = { id: string; labelKey: string }

const FILTERS: FilterDef[] = [
  { id: 'all', labelKey: 'queue.filter.all' },
  { id: 'review', labelKey: 'queue.filter.review' },
  { id: 'sent', labelKey: 'queue.filter.sent' },
  { id: 'listed', labelKey: 'queue.filter.listed' },
  { id: 'skipped', labelKey: 'queue.filter.skipped' },
  { id: 'failed', labelKey: 'queue.filter.failed' },
]

export function FilterChips({
  value,
  counts,
  onChange,
}: {
  value: string
  counts: Record<string, number>
  onChange: (id: string) => void
}) {
  const t = useT()
  return (
    <div className="flex flex-wrap gap-2" role="tablist" aria-label="Filtros da fila">
      {FILTERS.map((filter) => {
        const active = filter.id === value
        return (
          <button
            key={filter.id}
            type="button"
            role="tab"
            aria-selected={active}
            onClick={() => onChange(filter.id)}
            className={`inline-flex items-center gap-1.5 rounded-full border px-3 py-1 text-[12.5px] font-semibold transition-colors duration-150 ${
              active
                ? 'border-inbox bg-inbox text-white'
                : 'border-line bg-paper/80 text-muted hover:bg-hover hover:text-ink'
            }`}
          >
            {t(filter.labelKey)}
            <span
              className={`tabular-nums ${active ? 'text-white/80' : 'text-faint'}`}
            >
              {counts[filter.id] ?? 0}
            </span>
          </button>
        )
      })}
    </div>
  )
}