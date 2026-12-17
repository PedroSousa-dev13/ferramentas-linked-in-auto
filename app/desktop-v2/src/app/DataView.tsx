import { useState } from 'react'

import { getSnapshot, refresh, toast } from '../lib/store'
import { api, type Config, type PersonalFields } from '../lib/tauri'
import { useT } from '../lib/i18n'

function Field({
  label,
  value,
  onChange,
  placeholder,
}: {
  label: string
  value: string
  onChange: (value: string) => void
  placeholder?: string
}) {
  return (
    <label className="block">
      <span className="mb-1 block text-[12.5px] font-medium text-muted">{label}</span>
      <input
        value={value}
        onChange={(event) => onChange(event.target.value)}
        placeholder={placeholder}
        className="w-full rounded-[12px] border border-line bg-paper/85 px-3 py-2 text-[13.5px] text-ink outline-none placeholder:text-faint focus:border-inbox"
      />
    </label>
  )
}

/** Ecrã Dados: perfil pessoal (regras do LinkedIn) + CV + pasta de dados. */
export function DataView() {
  const snap = getSnapshot()
  const t = useT()
  const app = snap.app
  const [fields, setFields] = useState<PersonalFields | null>(null)
  const [saving, setSaving] = useState(false)
  const [cfg, setCfg] = useState<Config | null>(null)

  if (!app) return <div className="text-[14px] text-photo">{t('common.loading')}</div>

  // Rascunho local; arranca sempre do snapshot mais recente.
  const draft: PersonalFields = fields ?? app.personal
  const set = (patch: Partial<PersonalFields>) => setFields({ ...draft, ...patch })
  const dirty = fields !== null

  const save = async () => {
    setSaving(true)
    try {
      await api.savePersonal(draft)
      setFields(null)
      toast(t('dados.saved'))
      void refresh()
    } catch (error) {
      toast(String(error))
    } finally {
      setSaving(false)
    }
  }

  // Rascunho das definições de browser/sessão (grava com o Config completo).
  const browserDraft: Config = cfg ?? (app.config as Config)
  const setBrowser = (patch: Partial<Config>) => setCfg({ ...browserDraft, ...patch })
  const browserDirty = cfg !== null
  const saveBrowser = async () => {
    setSaving(true)
    try {
      await api.saveConfig(browserDraft)
      setCfg(null)
      toast(t('browser.saved'))
      void refresh()
    } catch (error) {
      toast(String(error))
    } finally {
      setSaving(false)
    }
  }

  const currentExe = String(browserDraft.browser_path ?? '')
  const useReal = Boolean(browserDraft.use_real_profile)

  return (
    <div className="flex max-w-[880px] flex-col gap-4">
      <section className="rounded-[18px] bg-paper/95 p-5 shadow-panel">
        <div className="mb-3 flex items-center justify-between">
          <h2 className="text-[15px] font-semibold text-ink">{t('dados.personal')}</h2>
          <span className="text-[12px] text-muted">{t('dados.personal.note')}</span>
        </div>
        <div className="grid grid-cols-2 gap-3">
          <Field label={t('dados.first_name')} value={draft.first_name} onChange={(v) => set({ first_name: v })} placeholder="Pedro" />
          <Field label={t('dados.last_name')} value={draft.last_name} onChange={(v) => set({ last_name: v })} placeholder="Sousa" />
          <Field label={t('dados.email')} value={draft.email} onChange={(v) => set({ email: v })} placeholder="email@exemplo.pt" />
          <Field label={t('dados.phone')} value={draft.phone} onChange={(v) => set({ phone: v })} placeholder="+351 …" />
        </div>
        <div className="mt-4 flex items-center gap-2">
          <button
            type="button"
            onClick={() => void save()}
            disabled={!dirty || saving}
            className="rounded-[10px] bg-inbox px-3.5 py-2 text-[13px] font-semibold text-white disabled:opacity-50"
          >
            {saving ? t('dados.saving') : t('dados.save')}
          </button>
          {dirty && (
            <button
              type="button"
              onClick={() => setFields(null)}
              className="rounded-[10px] border border-line bg-paper px-3.5 py-2 text-[13px] font-semibold text-muted hover:bg-hover"
            >
              {t('dados.discard')}
            </button>
          )}
        </div>
      </section>

      <section className="rounded-[18px] bg-paper/95 p-5 shadow-panel">
        <h2 className="mb-3 text-[15px] font-semibold text-ink">{t('dados.cv')}</h2>
        <div className="flex items-center gap-2">
          <code className="min-w-0 flex-1 truncate rounded-[10px] border border-line bg-hover px-3 py-2 font-mono text-[12.5px] text-ink-2">
            {draft.resume_path || t('dados.cv.none')}
          </code>
          <button
            type="button"
            onClick={async () => {
              const picked = await api.pickResume()
              if (picked) set({ resume_path: picked })
            }}
            className="rounded-[10px] border border-line bg-paper px-3.5 py-2 text-[13px] font-semibold text-ink hover:bg-hover"
          >
            {t('dados.cv.pick')}
          </button>
          {draft.resume_path && (
            <button
              type="button"
              onClick={() => set({ resume_path: '' })}
              className="rounded-[10px] border border-line bg-paper px-3 py-2 text-[13px] font-semibold text-danger-ink hover:bg-hover"
            >
              {t('dados.cv.remove')}
            </button>
          )}
        </div>
        <p className="mt-2 text-[12px] text-faint">
          {t('dados.cv.hint')}
        </p>
      </section>

      {/* Navegador e sessão: escolha do browser + sessões do utilizador. */}
      <section className="rounded-[18px] bg-paper/95 p-5 shadow-panel">
        <h2 className="mb-1 text-[15px] font-semibold text-ink">{t('browser.title')}</h2>
        <p className="mb-3 text-[12px] text-muted">{t('browser.subtitle')}</p>

        <div className="flex flex-col gap-1.5">
          {/* Automático. */}
          <label className="flex cursor-pointer items-center gap-2.5 rounded-[10px] border border-line px-3 py-2 hover:bg-hover">
            <input
              type="radio"
              name="browser"
              checked={currentExe.trim() === ''}
              onChange={() => setBrowser({ browser_path: '' })}
              className="accent-[#0A66C2]"
            />
            <span className="text-[13px] text-ink">{t('browser.auto')}</span>
            <span className="ml-auto text-[11.5px] text-muted">
              {(app.browsers ?? [])[0]
                ? t('browser.detected', { name: (app.browsers ?? [])[0].name })
                : t('browser.none')}
            </span>
          </label>

          {/* Browsers instalados. */}
          {(app.browsers ?? []).map((info) => (
            <label
              key={info.path}
              className="flex cursor-pointer items-center gap-2.5 rounded-[10px] border border-line px-3 py-2 hover:bg-hover"
            >
              <input
                type="radio"
                name="browser"
                checked={currentExe === info.path}
                onChange={() => setBrowser({ browser_path: info.path })}
                className="accent-[#0A66C2]"
              />
              <span className="text-[13px] text-ink">{info.name}</span>
              <code className="ml-auto max-w-[300px] truncate font-mono text-[11px] text-faint" title={info.path}>
                {info.path}
              </code>
            </label>
          ))}
        </div>

        <div className="mt-4 border-t border-line pt-3">
          <label className="flex cursor-pointer items-start gap-2.5">
            <button
              type="button"
              role="switch"
              aria-checked={useReal}
              onClick={() => setBrowser({ use_real_profile: !useReal })}
              className={`mt-0.5 h-[22px] w-[38px] shrink-0 rounded-full border transition-colors duration-150 ${
                useReal ? 'border-inbox bg-inbox' : 'border-line-strong bg-hover'
              }`}
            >
              <span
                className={`block size-[16px] rounded-full bg-white shadow transition-transform duration-150 ${
                  useReal ? 'translate-x-[19px]' : 'translate-x-[2px]'
                }`}
              />
            </button>
            <span>
              <span className="block text-[13px] font-medium text-ink">{t('browser.use_real')}</span>
              <span className="mt-0.5 block text-[11.5px] leading-snug text-muted">{t('browser.use_real_hint')}</span>
            </span>
          </label>
          {useReal && (
            <p className="mt-2 text-[11.5px] text-faint">
              {app.realProfile ? (
                <>
                  {t('browser.real_path')}:{' '}
                  <code className="font-mono" title={app.realProfile}>{app.realProfile}</code>
                </>
              ) : (
                t('browser.real_missing')
              )}
            </p>
          )}
        </div>

        <div className="mt-4 flex items-center gap-2">
          <button
            type="button"
            onClick={() => void saveBrowser()}
            disabled={!browserDirty || saving}
            className="rounded-[10px] bg-inbox px-3.5 py-2 text-[13px] font-semibold text-white disabled:opacity-50"
          >
            {saving ? t('dados.saving') : t('browser.save')}
          </button>
          {browserDirty && (
            <button
              type="button"
              onClick={() => setCfg(null)}
              className="rounded-[10px] border border-line bg-paper px-3.5 py-2 text-[13px] font-semibold text-muted hover:bg-hover"
            >
              {t('dados.discard')}
            </button>
          )}
        </div>
      </section>

      <section className="rounded-[18px] bg-paper/95 p-5 shadow-panel">
        <h2 className="mb-2 text-[15px] font-semibold text-ink">{t('dados.folder')}</h2>
        <code className="block truncate rounded-[10px] border border-line bg-hover px-3 py-2 font-mono text-[12.5px] text-ink-2">
          {app.dataDir}
        </code>
        <button
          type="button"
          onClick={() => void api.openDataDir()}
          className="mt-3 rounded-[10px] border border-line bg-paper px-3.5 py-2 text-[13px] font-semibold text-ink hover:bg-hover"
        >
          {t('dados.folder.open')}
        </button>
      </section>
    </div>
  )
}