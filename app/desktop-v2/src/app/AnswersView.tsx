import { useState, useSyncExternalStore } from 'react'

import { getSnapshot, refresh, subscribe, toast } from '../lib/store'
import { api, type Profile } from '../lib/tauri'
import { useT } from '../lib/i18n'

type Rule = { matches: string; value: string }
type RuleKind = 'answer' | 'choice'

/** Ecrã Respostas: regras de texto e de escolha do perfil. */
export function AnswersView() {
  const snap = useSyncExternalStore(subscribe, getSnapshot)
  const t = useT()
  const profile = (snap.app?.profile as Profile | undefined) ?? null
  const [draft, setDraft] = useState<Profile | null>(null)
  const [kind, setKind] = useState<RuleKind>('answer')
  const [rule, setRule] = useState<Rule>({ matches: '', value: '' })

  if (!profile) return <div className="text-[14px] text-photo">{t('common.loading')}</div>
  const p: Profile = draft ?? profile
  const answers = (p.answers ?? []) as unknown as { matches: string[]; value: string }[]
  const choices = (p.choices ?? []) as unknown as { matches: string[]; value: string }[]

  const rows: { kind: RuleKind; matches: string[]; value: string }[] = [
    ...answers.map((a) => ({ kind: 'answer' as const, matches: a.matches ?? [], value: a.value })),
    ...choices.map((c) => ({ kind: 'choice' as const, matches: c.matches ?? [], value: c.value })),
  ]

  const add = () => {
    const matches = rule.matches
      .split(',')
      .map((m) => m.trim())
      .filter(Boolean)
    if (matches.length === 0 || rule.value.trim().length === 0) {
      toast('Preenche as palavras-chave e o valor.')
      return
    }
    const next: Profile = JSON.parse(JSON.stringify(p))
    const list = kind === 'answer' ? (next.answers ?? []) : (next.choices ?? [])
    list.push({ matches, value: rule.value.trim() })
    if (kind === 'answer') next.answers = list
    else next.choices = list
    setDraft(next)
    setRule({ matches: '', value: '' })
  }

  const remove = (index: number) => {
    const next: Profile = JSON.parse(JSON.stringify(p))
    const list = [...rows]
    const target = list[index]
    const bucket = target.kind === 'answer' ? (next.answers ?? []) : (next.choices ?? [])
    const at = bucket.findIndex((b: { matches: string[] }) => (b.matches ?? []).join(',') === target.matches.join(','))
    if (at >= 0) bucket.splice(at, 1)
    if (target.kind === 'answer') next.answers = bucket
    else next.choices = bucket
    setDraft(next)
  }

  const save = async () => {
    try {
      await api.saveProfile(p)
      setDraft(null)
      toast('Regras guardadas no perfil.')
      void refresh()
    } catch (error) {
      toast(String(error))
    }
  }

  return (
    <div className="flex max-w-[880px] flex-col gap-4">
      <section className="rounded-[18px] bg-paper/95 p-5 shadow-panel">
        <h2 className="mb-3 text-[15px] font-semibold text-ink">{t('respostas.new')}</h2>
        <div className="flex flex-col gap-3">
          <div className="flex gap-2">
            {(
              [
                { id: 'answer', labelKey: 'respostas.kind.answer' },
                { id: 'choice', labelKey: 'respostas.kind.choice' },
              ] as const
            ).map((option) => (
              <button
                key={option.id}
                type="button"
                onClick={() => setKind(option.id)}
                className={`rounded-full border px-3 py-1 text-[12.5px] font-semibold ${
                  kind === option.id ? 'border-inbox bg-inbox text-white' : 'border-line bg-paper text-muted hover:bg-hover'
                }`}
              >
                {t(option.labelKey)}
              </button>
            ))}
          </div>
          <label className="block">
            <span className="mb-1 block text-[12.5px] font-medium text-muted">
              {t('respostas.matches')}
            </span>
            <input
              value={rule.matches}
              onChange={(event) => setRule({ ...rule, matches: event.target.value })}
              placeholder="telefone, celular, mobile"
              className="w-full rounded-[12px] border border-line bg-paper/85 px-3 py-2 text-[13.5px] text-ink outline-none focus:border-inbox"
            />
          </label>
          <label className="block">
            <span className="mb-1 block text-[12.5px] font-medium text-muted">
              {t(kind === 'answer' ? 'respostas.value' : 'respostas.value.choice')}
            </span>
            <input
              value={rule.value}
              onChange={(event) => setRule({ ...rule, value: event.target.value })}
              className="w-full rounded-[12px] border border-line bg-paper/85 px-3 py-2 text-[13.5px] text-ink outline-none focus:border-inbox"
            />
          </label>
          <div>
            <button
              type="button"
              onClick={add}
              className="rounded-[10px] border border-inbox px-3.5 py-2 text-[13px] font-semibold text-inbox-ink hover:bg-hover"
            >
              {t('respostas.add')}
            </button>
          </div>
        </div>
      </section>

      <section className="rounded-[18px] bg-paper/95 p-5 shadow-panel">
        <h2 className="mb-3 text-[15px] font-semibold text-ink">{t('respostas.saved.title', { n: rows.length })}</h2>
        <ul className="divide-y divide-line">
          {rows.map((row, index) => (
            <li key={`${row.kind}-${index}-${row.matches.join(',')}`} className="flex items-center gap-3 py-2">
              <span
                className={`rounded-full border px-2 py-0.5 text-[11px] font-semibold ${
                  row.kind === 'answer' ? 'border-inbox/40 text-inbox-ink' : 'border-upcoming/40 text-upcoming-ink'
                }`}
              >
                {t(row.kind === 'answer' ? 'respostas.type.answer' : 'respostas.type.choice')}
              </span>
              <div className="min-w-0 flex-1">
                <div className="truncate text-[13px] font-semibold text-ink">{row.value || '(vazio)'}</div>
                <div className="truncate text-[11.5px] text-muted">{row.matches.join(', ')}</div>
              </div>
              <button
                type="button"
                onClick={() => remove(index)}
                className="rounded-[8px] border border-line bg-paper px-2.5 py-1 text-[12px] font-semibold text-danger-ink hover:bg-hover"
              >
                Remover
              </button>
            </li>
          ))}
          {rows.length === 0 && (
            <li className="py-2 text-[12.5px] text-muted">{t('respostas.saved.empty')}</li>
          )}
        </ul>
      </section>

      <div className="flex items-center gap-2">
        <button
          type="button"
          onClick={() => void save()}
          disabled={!draft}
          className="rounded-[10px] bg-inbox px-3.5 py-2 text-[13px] font-semibold text-white disabled:opacity-50"
        >
          {t('respostas.save')}
        </button>
        {draft && (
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