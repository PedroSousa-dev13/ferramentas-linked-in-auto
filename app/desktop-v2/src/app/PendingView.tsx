import { useState } from 'react'

import { answerPending, dismissPending, getSnapshot } from '../lib/store'
import { CHAR_LIMIT, TEMPLATE_VARS, fillTemplate } from '../lib/templates'
import { useT } from '../lib/i18n'

/** Pendentes: lista de perguntas sem resposta + editor que cria regra no perfil. */
export function PendingView() {
  const snap = getSnapshot()
  const t = useT()
  const items = snap.app?.pending.items ?? []
  const [selectedKey, setSelectedKey] = useState<string | null>(null)
  const [draft, setDraft] = useState('')

  const profile = snap.app?.profile as { answers?: { matches?: string[]; value?: string }[] } | undefined
  const selected = items.find((item) => item.question === selectedKey) ?? items[0] ?? null

  if (items.length === 0) {
    return (
      <div className="frost max-w-[520px] rounded-[18px] p-6 text-center shadow-panel">
        <h2 className="text-[17px] font-semibold text-ink">{t('pending.empty.title')}</h2>
        <p className="mt-1.5 text-[13px] text-muted">
          {t('pending.empty.body')}
        </p>
      </div>
    )
  }

  return (
    <div className="grid max-w-[880px] grid-cols-[minmax(0,280px)_minmax(0,1fr)] items-start gap-4">
      {/* Lista. */}
      <div className="frost overflow-hidden rounded-[18px] shadow-panel">
        <div className="border-b border-line px-4 py-2.5 text-[11px] font-semibold uppercase tracking-[0.06em] text-muted">
          {t(items.length === 1 ? 'pending.count' : 'pending.count_plural', { n: items.length })}
        </div>
        <ul className="divide-y divide-line">
          {items.map((item) => {
            const active = item.question === (selected?.question ?? '')
            return (
              <li key={item.question}>
                <button
                  type="button"
                  onClick={() => {
                    setSelectedKey(item.question)
                    setDraft('')
                  }}
                  className={`w-full px-4 py-2.5 text-left ${active ? 'bg-active' : 'hover:bg-hover'}`}
                >
                  <div className="truncate text-[13px] font-semibold text-ink">{item.question}</div>
                  <div className="truncate text-[11.5px] text-muted">
                    {[item.company, t(item.kind === 'choice' ? 'pending.editor.kind.choice' : 'pending.editor.kind.text')].filter(Boolean).join(' · ')}
                  </div>
                </button>
              </li>
            )
          })}
        </ul>
      </div>

      {/* Editor. */}
      {selected && (
        <div className="frost rounded-[18px] p-5 shadow-panel">
          <h2 className="text-[15px] font-semibold text-ink">{selected.question}</h2>
          <p className="mt-1 text-[12.5px] text-muted">
            {t('pending.editor.kind', {
              kind: t(selected.kind === 'choice' ? 'pending.editor.kind.choice' : 'pending.editor.kind.text'),
              company: selected.company || '—',
            })}
            {selected.title ? ` · ${selected.title}` : ''}
          </p>
          {selected.kind !== 'choice' && (
            <div className="mt-3 flex flex-wrap gap-1.5">
              {TEMPLATE_VARS.map((v) => (
                <button
                  key={v.token}
                  type="button"
                  onClick={() => setDraft((d) => fillTemplate(d + v.token, profile))}
                  className="rounded-full border border-line bg-paper px-2 py-0.5 font-mono text-[11.5px] text-muted hover:bg-hover hover:text-ink"
                  title={v.hint}
                >
                  {v.token}
                </button>
              ))}
            </div>
          )}
          <textarea
            value={draft}
            onChange={(event) => setDraft(event.target.value.slice(0, CHAR_LIMIT))}
            rows={5}
            placeholder={t(selected.kind === 'choice' ? 'pending.editor.placeholder.choice' : 'pending.editor.placeholder.text')}
            className="mt-3 w-full resize-y rounded-[12px] border border-line bg-paper/85 p-3 text-[13.5px] text-ink outline-none placeholder:text-faint focus:border-inbox"
          />
          <div className="mt-1 flex items-center justify-between text-[11.5px] text-faint">
            <span>{t('pending.editor.hint')}</span>
            <span className="tabular-nums">
              {draft.length} / {CHAR_LIMIT}
            </span>
          </div>
          <div className="mt-4 flex gap-2">
            <button
              type="button"
              disabled={draft.trim().length === 0}
              onClick={() => {
                void answerPending(selected.question, draft.trim(), selected.kind)
                setDraft('')
                setSelectedKey(null)
              }}
              className="rounded-[10px] bg-inbox px-3.5 py-2 text-[13px] font-semibold text-white disabled:opacity-50"
            >
              {t('pending.editor.save')}
            </button>
            <button
              type="button"
              onClick={() => {
                void dismissPending(selected.question)
                setSelectedKey(null)
              }}
              className="rounded-[10px] border border-line bg-paper px-3.5 py-2 text-[13px] font-semibold text-muted hover:bg-hover hover:text-ink"
            >
              {t('pending.editor.dismiss')}
            </button>
          </div>
        </div>
      )}
    </div>
  )
}