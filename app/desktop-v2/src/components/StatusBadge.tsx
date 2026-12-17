import type { QueueStatus } from '../lib/tauri'
import { useT } from '../lib/i18n'

const MAP: Record<QueueStatus, { key: string; className: string }> = {
  Sent: { key: 'status.sent', className: 'text-success-ink border-success/40' },
  DryRun: { key: 'status.dry_run', className: 'text-inbox-ink border-inbox/40' },
  Listed: { key: 'status.listed', className: 'text-muted border-line-strong' },
  NeedsAnswers: { key: 'status.needs', className: 'text-today-ink border-today/40' },
  Skipped: { key: 'status.skipped', className: 'text-muted border-line-strong' },
  Failed: { key: 'status.failed', className: 'text-danger-ink border-danger/40' },
}

export function StatusBadge({ status }: { status: QueueStatus }) {
  const t = useT()
  const entry = MAP[status] ?? MAP.Skipped
  return (
    <span
      className={`inline-flex items-center rounded-full border px-2 py-0.5 text-[12px] font-semibold whitespace-nowrap ${entry.className}`}
    >
      {t(entry.key)}
    </span>
  )
}

export function statusLabelKey(status: QueueStatus): string {
  return (MAP[status] ?? MAP.Skipped).key
}