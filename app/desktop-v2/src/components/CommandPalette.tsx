import { AnimatePresence, motion } from 'motion/react'
import { useEffect, useMemo, useState, useSyncExternalStore } from 'react'

import { navigate } from '../router'
import { getSnapshot, runPause, runResume, runStart, runStop, setScene, subscribe, toast } from '../lib/store'
import { api } from '../lib/tauri'
import { useT, translate } from '../lib/i18n'
import { SCENES } from './Scenery'

type Command = { id: string; group: string; label: string; hint?: string; run: () => void }

/** Command palette (Ctrl+K) — a marca do projeto de referência. */
export function CommandPalette({ open, onClose }: { open: boolean; onClose: () => void }) {
  const [query, setQuery] = useState('')
  const [index, setIndex] = useState(0)

  useEffect(() => {
    if (open) {
      setQuery('')
      setIndex(0)
    }
  }, [open])

  const snap = useSyncExternalStore(subscribe, getSnapshot)
  const t = useT()
  const commands = useMemo<Command[]>(() => {
    const nav = [
      { id: 'nav-inicio', labelKey: 'nav.inicio', to: '/' },
      { id: 'nav-fila', labelKey: 'nav.fila', to: '/fila' },
      { id: 'nav-pendentes', labelKey: 'nav.pendentes', to: '/pendentes' },
      { id: 'nav-dados', labelKey: 'nav.dados', to: '/dados' },
      { id: 'nav-pesquisas', labelKey: 'nav.pesquisas', to: '/pesquisas' },
      { id: 'nav-respostas', labelKey: 'nav.respostas', to: '/respostas' },
      { id: 'nav-estatisticas', labelKey: 'nav.estatisticas', to: '/estatisticas' },
      { id: 'nav-historico', labelKey: 'nav.historico', to: '/historico' },
      { id: 'nav-styleguide', labelKey: 'sidebar.styleguide', to: '/styleguide' },
    ]
    const list: Command[] = nav.map((item) => ({
      id: item.id,
      group: t('palette.group.nav'),
      label: t(item.labelKey),
      run: () => navigate(item.to),
    }))
    list.push(
      {
        id: 'run-toggle',
        group: t('palette.group.run'),
        label: snap.running ? t('palette.run.stop') : t('palette.run.start'),
        hint: 'Ctrl+Enter',
        run: () => (snap.running ? void runStop() : void runStart()),
      },
      {
        id: 'run-pause',
        group: t('palette.group.run'),
        label: snap.runStatus === 'Pausado' ? t('palette.run.resume') : t('palette.run.pause'),
        run: () => (snap.runStatus === 'Pausado' ? void runResume() : void runPause()),
      },
      {
        id: 'validate',
        group: t('palette.group.run'),
        label: t('palette.validate'),
        run: async () => {
          const report = await api.validate()
          toast(report.ok ? t('palette.validate.ok') : translate(snap.lang, 'toast.validate.fail', { error: report.errors[0] ?? '' }))
        },
      },
      { id: 'open-data', group: t('palette.group.system'), label: t('palette.open_data'), run: () => void api.openDataDir() },
      ...SCENES.map((scene) => ({
        id: `scene-${scene.id}`,
        group: t('palette.group.scene'),
        label: t('common.scene', { name: scene.name }),
        hint: snap.scene === scene.id ? t('common.scene.current') : undefined,
        run: () => setScene(scene.id),
      })),
    )
    return list
  }, [snap.running, snap.runStatus, snap.scene, snap.lang, t])

  const filtered = commands.filter((c) => c.label.toLowerCase().includes(query.trim().toLowerCase()))

  useEffect(() => {
    if (!open) return
    const onKey = (event: KeyboardEvent) => {
      if (event.key === 'Escape') {
        onClose()
      } else if (event.key === 'ArrowDown') {
        event.preventDefault()
        setIndex((i) => Math.min(filtered.length - 1, i + 1))
      } else if (event.key === 'ArrowUp') {
        event.preventDefault()
        setIndex((i) => Math.max(0, i - 1))
      } else if (event.key === 'Enter') {
        event.preventDefault()
        const command = filtered[index]
        if (command) {
          command.run()
          onClose()
        }
      }
    }
    window.addEventListener('keydown', onKey)
    return () => window.removeEventListener('keydown', onKey)
  }, [open, filtered, index, onClose])

  let lastGroup = ''

  return (
    <AnimatePresence>
      {open && (
        <motion.div
          key="palette"
          className="fixed inset-0 z-50 flex items-start justify-center bg-[#0b1d24]/35 p-6 pt-[14vh]"
          initial={{ opacity: 0 }}
          animate={{ opacity: 1 }}
          exit={{ opacity: 0 }}
          transition={{ duration: 0.15 }}
          onClick={onClose}
        >
          <motion.div
            role="dialog"
            aria-label="Command palette"
            initial={{ y: -14, opacity: 0, scale: 0.98 }}
            animate={{ y: 0, opacity: 1, scale: 1 }}
            exit={{ y: -10, opacity: 0, scale: 0.98 }}
            transition={{ type: 'spring', stiffness: 400, damping: 32 }}
            onClick={(event) => event.stopPropagation()}
            className="frost w-full max-w-[520px] overflow-hidden rounded-[22px] shadow-panel"
          >
            <input
              autoFocus
              value={query}
              onChange={(event) => {
                setQuery(event.target.value)
                setIndex(0)
              }}
              placeholder={t('palette.placeholder')}
              className="w-full border-b border-line bg-transparent px-5 py-4 text-[16px] text-ink outline-none placeholder:text-faint"
            />
            <ul className="max-h-[300px] overflow-y-auto p-2">
              {filtered.map((command, i) => {
                const header = command.group !== lastGroup ? command.group : null
                lastGroup = command.group
                return (
                  <li key={command.id}>
                    {header && (
                      <div className="px-3 pb-1 pt-2 text-[11px] font-semibold uppercase tracking-[0.06em] text-muted">
                        {header}
                      </div>
                    )}
                    <button
                      type="button"
                      onMouseEnter={() => setIndex(i)}
                      onClick={() => {
                        command.run()
                        onClose()
                      }}
                      className={`flex w-full items-center gap-3 rounded-[10px] px-3 py-2 text-left text-[13.5px] ${
                        i === index ? 'bg-active text-ink' : 'text-ink-2 hover:bg-hover'
                      }`}
                    >
                      {command.label}
                      {command.hint && <span className="ml-auto text-[11.5px] text-faint">{command.hint}</span>}
                    </button>
                  </li>
                )
              })}
              {filtered.length === 0 && (
                <li className="px-3 py-4 text-[13px] text-muted">{t('palette.empty')}</li>
              )}
            </ul>
          </motion.div>
        </motion.div>
      )}
    </AnimatePresence>
  )
}