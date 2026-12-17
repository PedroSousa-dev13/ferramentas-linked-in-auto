import { useEffect, useState, useSyncExternalStore } from 'react'

import { getSnapshot, refresh, subscribe, toast } from '../lib/store'
import { api, type Catalog, type Config } from '../lib/tauri'
import { useT } from '../lib/i18n'

function Switch({
  label,
  checked,
  onChange,
  hint,
}: {
  label: string
  checked: boolean
  onChange: (value: boolean) => void
  hint?: string
}) {
  return (
    <label className="flex items-start gap-2.5">
      <button
        type="button"
        role="switch"
        aria-checked={checked}
        onClick={() => onChange(!checked)}
        className={`mt-0.5 h-[22px] w-[38px] shrink-0 rounded-full border transition-colors duration-150 ${
          checked ? 'border-inbox bg-inbox' : 'border-line-strong bg-hover'
        }`}
      >
        <span
          className={`block size-[16px] rounded-full bg-white shadow transition-transform duration-150 ${
            checked ? 'translate-x-[19px]' : 'translate-x-[2px]'
          }`}
        />
      </button>
      <span>
        <span className="block text-[13px] font-medium text-ink">{label}</span>
        {hint && <span className="block text-[11.5px] leading-snug text-muted">{hint}</span>}
      </span>
    </label>
  )
}

/** Ecrã Pesquisas: geração automática (keywords + localização) ou URLs manuais. */
export function SearchesView() {
  const snap = useSyncExternalStore(subscribe, getSnapshot)
  const t = useT()
  const config = (snap.app?.config as Config | undefined) ?? null
  const [catalog, setCatalog] = useState<Catalog | null>(null)
  const [draft, setDraft] = useState<Config | null>(null)
  const [presetName, setPresetName] = useState('')

  useEffect(() => {
    void api.catalog().then(setCatalog).catch((e) => toast(String(e)))
  }, [])

  if (!config) return <div className="text-[14px] text-photo">{t('common.loading')}</div>
  const d: Config = draft ?? config
  const set = (patch: Partial<Config>) => setDraft({ ...d, ...patch })
  const dirty = draft !== null

  const save = async () => {
    try {
      await api.saveConfig(d)
      setDraft(null)
      toast('Pesquisas guardadas.')
      void refresh()
    } catch (error) {
      toast(String(error))
    }
  }

  return (
    <div className="flex max-w-[880px] flex-col gap-4">
      <section className="rounded-[18px] bg-paper/95 p-5 shadow-panel">
        <h2 className="mb-3 text-[15px] font-semibold text-ink">{t('pesquisas.mode')}</h2>
        <div className="flex flex-col gap-3">
          <Switch
            label={t('pesquisas.auto')}
            checked={Boolean(d.auto_searches)}
            onChange={(v) => set({ auto_searches: v })}
            hint={t('pesquisas.auto.hint')}
          />
          <Switch
            label={t('pesquisas.remote')}
            checked={Boolean(d.remote_only)}
            onChange={(v) => set({ remote_only: v })}
            hint={t('pesquisas.remote.hint')}
          />
        </div>
      </section>

      {d.auto_searches ? (
        <section className="rounded-[18px] bg-paper/95 p-5 shadow-panel">
          <h2 className="mb-3 text-[15px] font-semibold text-ink">{t('home.setup.pesquisas.detail')}</h2>
          <label className="block">
            <span className="mb-1 block text-[12.5px] font-medium text-muted">{t('pesquisas.keywords')}</span>
            <textarea
              value={(d.keywords ?? []).join('\n')}
              rows={4}
              onChange={(event) => set({ keywords: event.target.value.split('\n').map((s) => s.trim()).filter(Boolean) })}
              className="w-full resize-y rounded-[12px] border border-line bg-paper/85 p-3 text-[13.5px] text-ink outline-none focus:border-inbox"
              placeholder={'backend\nreact\nproduct manager'}
            />
          </label>
          <div className="mt-3 grid grid-cols-2 gap-3">
            <label className="block">
              <span className="mb-1 block text-[12.5px] font-medium text-muted">{t('pesquisas.city')}</span>
              <input
                value={String(d.city ?? '')}
                onChange={(event) => set({ city: event.target.value })}
                className="w-full rounded-[12px] border border-line bg-paper/85 px-3 py-2 text-[13.5px] text-ink outline-none focus:border-inbox"
              />
            </label>
            <label className="block">
              <span className="mb-1 block text-[12.5px] font-medium text-muted">
                Código postal {catalog && d.country ? `· ${catalog.countries.find((c) => c.name === d.country)?.postal_hint ?? ''}` : ''}
              </span>
              <input
                value={String(d.postal_code ?? '')}
                onChange={(event) => set({ postal_code: event.target.value })}
                className="w-full rounded-[12px] border border-line bg-paper/85 px-3 py-2 text-[13.5px] text-ink outline-none focus:border-inbox"
              />
            </label>
          </div>
        </section>
      ) : (
        <section className="rounded-[18px] bg-paper/95 p-5 shadow-panel">
          <h2 className="mb-3 text-[15px] font-semibold text-ink">{t('pesquisas.manual')}</h2>
          <textarea
            value={(d.searches ?? []).join('\n')}
            rows={6}
            onChange={(event) => set({ searches: event.target.value.split('\n').map((s) => s.trim()).filter(Boolean) })}
            className="w-full resize-y rounded-[12px] border border-line bg-paper/85 p-3 font-mono text-[12.5px] text-ink outline-none focus:border-inbox"
            placeholder="https://www.linkedin.com/jobs/search/?f_AL=true&keywords=backend"
          />
        </section>
      )}

      {/* Presets de pesquisa. */}
      <section className="rounded-[18px] bg-paper/95 p-5 shadow-panel">
        <div className="mb-3 flex items-center justify-between">
          <h2 className="text-[15px] font-semibold text-ink">{t('pesquisas.presets')}</h2>
          <div className="flex gap-2">
            <input
              value={presetName}
              onChange={(event) => setPresetName(event.target.value)}
              placeholder={t('pesquisas.presets.name')}
              className="w-[160px] rounded-[10px] border border-line bg-paper/85 px-2.5 py-1.5 text-[12.5px] text-ink outline-none focus:border-inbox"
            />
            <button
              type="button"
              disabled={presetName.trim().length === 0}
              onClick={() => {
                const profiles = [...(d.search_profiles ?? [])]
                profiles.push({
                  name: presetName.trim(),
                  keywords: [...(d.keywords ?? [])],
                  searches: [...(d.searches ?? [])],
                  auto_searches: Boolean(d.auto_searches),
                  remote_only: Boolean(d.remote_only),
                  city: String(d.city ?? ''),
                  postal_code: String(d.postal_code ?? ''),
                })
                set({ search_profiles: profiles })
                setPresetName('')
              }}
              className="rounded-[10px] bg-inbox px-3 py-1.5 text-[12.5px] font-semibold text-white disabled:opacity-50"
            >
              {t('pesquisas.presets.save')}
            </button>
          </div>
        </div>
        <ul className="divide-y divide-line">
          {(d.search_profiles ?? []).map((preset, index) => (
            <li key={`${preset.name}-${index}`} className="flex items-center gap-3 py-2">
              <span className="min-w-0 flex-1 truncate text-[13px] font-semibold text-ink">{preset.name}</span>
              <span className="text-[11.5px] text-muted">
                {t('pesquisas.presets.summary', {
                  k: (preset.keywords ?? []).length,
                  local: preset.city || preset.postal_code || t('pesquisas.presets.nolocal'),
                })}
              </span>
              <button
                type="button"
                onClick={() =>
                  set({
                    keywords: [...(preset.keywords ?? [])],
                    searches: [...(preset.searches ?? [])],
                    auto_searches: preset.auto_searches,
                    remote_only: preset.remote_only,
                    city: preset.city,
                    postal_code: preset.postal_code,
                  })
                }
                className="rounded-[8px] border border-line bg-paper px-2.5 py-1 text-[12px] font-semibold text-ink hover:bg-hover"
              >
                {t('pesquisas.presets.apply')}
              </button>
              <button
                type="button"
                onClick={() => set({ search_profiles: (d.search_profiles ?? []).filter((_, i) => i !== index) })}
                className="rounded-[8px] border border-line bg-paper px-2.5 py-1 text-[12px] font-semibold text-danger-ink hover:bg-hover"
              >
                {t('pesquisas.presets.remove')}
              </button>
            </li>
          ))}
          {(d.search_profiles ?? []).length === 0 && (
            <li className="py-2 text-[12.5px] text-muted">{t('pesquisas.presets.empty')}</li>
          )}
        </ul>
      </section>

      <div className="flex items-center gap-2">
        <button
          type="button"
          onClick={() => void save()}
          disabled={!dirty}
          className="rounded-[10px] bg-inbox px-3.5 py-2 text-[13px] font-semibold text-white disabled:opacity-50"
        >
          {t('pesquisas.save')}
        </button>
        {dirty && (
          <button
            type="button"
            onClick={() => setDraft(null)}
            className="rounded-[10px] border border-line bg-paper px-3.5 py-2 text-[13px] font-semibold text-muted hover:bg-hover"
          >
            Descartar
          </button>
        )}
      </div>
    </div>
  )
}