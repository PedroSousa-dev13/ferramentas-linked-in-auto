import { useEffect, useState, useSyncExternalStore } from 'react'

import { Modal } from '../components/Modal'
import { getSnapshot, refresh, subscribe, toast } from '../lib/store'
import { api, type Config } from '../lib/tauri'
import { useT } from '../lib/i18n'

type RunMode = 'list_only' | 'dry_run' | 'live'

const MODES: { id: RunMode; labelKey: string; blurbKey: string; tone: string }[] = [
  { id: 'list_only', labelKey: 'pace.mode.list_only', blurbKey: 'pace.mode.list_only.blurb', tone: 'border-inbox' },
  { id: 'dry_run', labelKey: 'pace.mode.dry_run', blurbKey: 'pace.mode.dry_run.blurb', tone: 'border-success' },
  { id: 'live', labelKey: 'pace.mode.live', blurbKey: 'pace.mode.live.blurb', tone: 'border-danger' },
]

function NumberField({
  label,
  value,
  suffix,
  onChange,
  min,
  max,
}: {
  label: string
  value: string
  suffix?: string
  onChange: (value: string) => void
  min: number
  max: number
}) {
  const parsed = Number(value)
  const invalid = value.trim() !== '' && (Number.isNaN(parsed) || parsed < min || parsed > max)
  return (
    <label className="block">
      <span className="mb-1 block text-[12.5px] font-medium text-muted">
        {label}
        {suffix ? ` (${suffix})` : ''}
      </span>
      <input
        value={value}
        inputMode="numeric"
        onChange={(event) => onChange(event.target.value.replace(/[^0-9]/g, ''))}
        className={`w-full rounded-[12px] border bg-paper/85 px-3 py-2 text-[13.5px] tabular-nums text-ink outline-none ${
          invalid ? 'border-danger' : 'border-line focus:border-inbox'
        }`}
      />
      {invalid && <span className="mt-0.5 block text-[11.5px] text-danger-ink">entre {min} e {max}</span>}
    </label>
  )
}

function modeOf(config: Config): RunMode {
  if (config.list_only) return 'list_only'
  return config.dry_run ? 'dry_run' : 'live'
}

/** Modal "Ritmo e limites": modo, limite diário, intervalo e pausas. */
export function PaceSheet({ open, onClose }: { open: boolean; onClose: () => void }) {
  const snap = useSyncExternalStore(subscribe, getSnapshot)
  const t = useT()
  const config = (snap.app?.config as Config | undefined) ?? null

  const [mode, setMode] = useState<RunMode>('dry_run')
  const [limit, setLimit] = useState('10')
  const [interval, setInterval] = useState('15')
  const [pauseMin, setPauseMin] = useState('45')
  const [pauseMax, setPauseMax] = useState('120')
  const [saving, setSaving] = useState(false)

  // Ao abrir, o rascunho parte sempre do valor actual do core.
  useEffect(() => {
    if (!open || !config) return
    setMode(modeOf(config))
    setLimit(String(Number(config.max_applications_per_day) || 10))
    setInterval(String(Math.round(Number(config.application_interval_ms || 900_000) / 60_000)))
    setPauseMin(String(Math.round(Number(config.min_delay_ms || 45_000) / 1000)))
    setPauseMax(String(Math.round(Number(config.max_delay_ms || 120_000) / 1000)))
  }, [open, config])

  const save = async () => {
    if (!config) return
    const next: Config = { ...config }
    next.list_only = mode === 'list_only'
    next.dry_run = mode === 'dry_run'
    next.max_applications_per_day = Math.max(1, Number(limit) || 1)
    next.application_interval_ms = Math.max(1, Number(interval) || 1) * 60_000
    next.min_delay_ms = Math.max(5, Number(pauseMin) || 5) * 1000
    next.max_delay_ms = Math.max(5, Number(pauseMax) || 5) * 1000
    setSaving(true)
    try {
      await api.saveConfig(next)
      toast('Ritmo atualizado.')
      void refresh()
      onClose()
    } catch (error) {
      toast(String(error))
    } finally {
      setSaving(false)
    }
  }

  return (
    <Modal open={open} title={t('pace.title')} onClose={onClose}>
      <div className="flex flex-col gap-3">
        {MODES.map((item) => (
          <button
            key={item.id}
            type="button"
            onClick={() => setMode(item.id)}
            className={`rounded-[12px] border bg-paper/80 p-3 text-left transition-colors duration-150 ${
              mode === item.id ? `${item.tone} bg-active/40` : 'border-line hover:bg-hover'
            }`}
          >
            <span className={`text-[13px] font-semibold ${mode === item.id ? 'text-ink' : 'text-muted'}`}>
              {t(item.labelKey)}
            </span>
            <span className="mt-0.5 block text-[11.5px] leading-snug text-muted">{t(item.blurbKey)}</span>
          </button>
        ))}

        <div className="grid grid-cols-2 gap-3 border-t border-line pt-3">
          <NumberField label={t('pace.limit')} value={limit} onChange={setLimit} min={1} max={50} />
          <NumberField label={t('pace.interval')} suffix="min" value={interval} onChange={setInterval} min={1} max={720} />
          <NumberField label={t('pace.pause.min')} suffix="s · mín" value={pauseMin} onChange={setPauseMin} min={5} max={600} />
          <NumberField label={t('pace.pause.max')} suffix="s · máx" value={pauseMax} onChange={setPauseMax} min={5} max={600} />
        </div>

        <div className="mt-1 flex justify-end gap-2">
          <button
            type="button"
            onClick={onClose}
            className="rounded-[10px] border border-line bg-paper px-3.5 py-2 text-[13px] font-semibold text-muted hover:bg-hover"
          >
            {t('pace.cancel')}
          </button>
          <button
            type="button"
            onClick={() => void save()}
            disabled={saving}
            className="rounded-[10px] bg-inbox px-3.5 py-2 text-[13px] font-semibold text-white disabled:opacity-50"
          >
            {saving ? t('dados.saving') : t('pace.save')}
          </button>
        </div>
      </div>
    </Modal>
  )
}