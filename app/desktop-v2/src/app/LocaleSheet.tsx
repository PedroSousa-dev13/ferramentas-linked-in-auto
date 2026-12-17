import { useEffect, useState, useSyncExternalStore } from 'react'

import { Modal } from '../components/Modal'
import { getSnapshot, refresh, subscribe, toast } from '../lib/store'
import { api, type Catalog, type Config } from '../lib/tauri'
import { useT } from '../lib/i18n'

/** Modal "Idioma e país" — grava de imediato, como no 1.º arranque do egui. */
export function LocaleSheet({ open, onClose }: { open: boolean; onClose: () => void }) {
  const snap = useSyncExternalStore(subscribe, getSnapshot)
  const t = useT()
  const config = (snap.app?.config as Config | undefined) ?? null
  const [catalog, setCatalog] = useState<Catalog | null>(null)
  const [language, setLanguage] = useState('Português')
  const [country, setCountry] = useState('Portugal')

  useEffect(() => {
    void api.catalog().then(setCatalog).catch((e) => toast(String(e)))
  }, [])

  useEffect(() => {
    if (!open || !config) return
    setLanguage(String(config.language || 'Português'))
    setCountry(String(config.country || 'Portugal'))
  }, [open, config])

  const save = async () => {
    try {
      await api.setLocale(language, country)
      toast(t('locale.saved'))
      void refresh()
      onClose()
    } catch (error) {
      toast(String(error))
    }
  }

  return (
    <Modal open={open} title={t('locale.title')} onClose={onClose}>
      <div className="flex flex-col gap-3">
        <label className="block">
          <span className="mb-1 block text-[12.5px] font-medium text-muted">{t('locale.language')}</span>
          <select
            value={language}
            onChange={(event) => setLanguage(event.target.value)}
            className="w-full rounded-[12px] border border-line bg-paper/85 px-3 py-2 text-[13.5px] text-ink outline-none focus:border-inbox"
          >
            {(catalog?.languages ?? ['Português', 'English']).map((lang) => (
              <option key={lang} value={lang}>
                {lang}
              </option>
            ))}
          </select>
        </label>
        <label className="block">
          <span className="mb-1 block text-[12.5px] font-medium text-muted">{t('locale.country')}</span>
          <select
            value={country}
            onChange={(event) => setCountry(event.target.value)}
            className="w-full rounded-[12px] border border-line bg-paper/85 px-3 py-2 text-[13.5px] text-ink outline-none focus:border-inbox"
          >
            {(catalog?.countries ?? [{ name: 'Portugal', dial_code: '+351', postal_hint: '0000-000' }]).map((c) => (
              <option key={c.name} value={c.name}>
                {c.name} ({c.dial_code})
              </option>
            ))}
          </select>
        </label>
        {catalog && (
          <p className="text-[11.5px] text-faint">
            {t('locale.postal', { hint: catalog.countries.find((c) => c.name === country)?.postal_hint ?? '—' })}
          </p>
        )}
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
            className="rounded-[10px] bg-inbox px-3.5 py-2 text-[13px] font-semibold text-white"
          >
            {t('pace.save')}
          </button>
        </div>
      </div>
    </Modal>
  )
}