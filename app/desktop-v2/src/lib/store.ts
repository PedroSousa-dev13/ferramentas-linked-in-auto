import {
  api,
  onLog,
  onPendingQuestion,
  onRunFinished,
  onRunStatus,
  onSentCount,
  type AppState,
} from './tauri'
import { translate, type Lang } from './i18n'
import type { SceneId } from '../components/Scenery'

/**
 * Loja externa (padrão `useSyncExternalStore`): um snapshot imutável vindo do
 * core Rust (`get_state`) e patches por eventos (`log`, `run-status`, …).
 * Equivalente ao `UiState` do egui, mas com o core como fonte de verdade.
 */

export type Snapshot = {
  app: AppState | null
  runStatus: string
  running: boolean
  logs: string[]
  toast: { key: number; message: string } | null
  /** Cena de fundo (estado visual, não persiste — P4). */
  scene: SceneId
  /** Idioma da UI, derivado de `config.language` do core. */
  lang: Lang
}

function languageOf(app: AppState): Lang {
  return String(app.config?.language ?? '').toLowerCase().startsWith('english') ? 'en' : 'pt'
}

let snapshot: Snapshot = {
  app: null,
  runStatus: 'idle',
  running: false,
  logs: [],
  toast: null,
  scene: 'dawn',
  lang: 'pt',
}

const listeners = new Set<() => void>()
let started = false
let toastSeq = 0

function emit() {
  for (const listener of listeners) listener()
}

function set(partial: Partial<Snapshot>) {
  snapshot = { ...snapshot, ...partial }
  emit()
}

export function subscribe(listener: () => void): () => void {
  listeners.add(listener)
  return () => listeners.delete(listener)
}

export function getSnapshot(): Snapshot {
  return snapshot
}

const LOG_CAP = 500
const TOAST_MS = 4500

export function toast(message: string) {
  toastSeq += 1
  set({ toast: { key: toastSeq, message } })
  window.setTimeout(() => {
    if (snapshot.toast?.key === toastSeq) set({ toast: null })
  }, TOAST_MS)
}

export function setScene(scene: SceneId) {
  set({ scene })
}

export async function refresh() {
  try {
    const app = await api.getState()
    set({ app, running: app.running, lang: languageOf(app) })
  } catch (error) {
    toast(translate(snapshot.lang, 'toast.get_state', { error: String(error) }))
  }
}

/** Liga os eventos do runner — chamar uma vez, no mount da app. */
export function init() {
  if (started) return
  started = true

  // Sem a ponte Tauri (QA no browser) não há eventos para escutar.
  if ('__TAURI_INTERNALS__' in window) {
    void onLog((lines) => set({ logs: [...snapshot.logs, ...lines].slice(-LOG_CAP) }))
    void onRunStatus((status) => set({ runStatus: status }))
    void onSentCount(() => void refresh())
    void onPendingQuestion(() => {
      toast(translate(snapshot.lang, 'toast.pending.new'))
      void refresh()
    })
    // O run termina com um estado ("Concluído", "Erro ao abrir o navegador",
    // "Login não detetado"…): mostrar no toast em vez de um `idle` mudo — o
    // dono tinha de abrir a Fila para perceber que o run falhara.
    void onRunFinished((status) => {
      set({ running: false })
      if (status) toast(status)
      void refresh()
    })
  }
  void refresh()
}

export async function runStart() {
  const check = await api.validate()
  if (!check.ok) {
    toast(translate(snapshot.lang, 'toast.validate.block'))
    return
  }
  set({ running: true, runStatus: 'A arrancar…' })
  try {
    await api.runStart()
  } catch (error) {
    set({ running: false, runStatus: 'idle' })
    toast(translate(snapshot.lang, 'toast.run_start', { error: String(error) }))
  }
}

export async function runPause() {
  try {
    await api.runPause()
    set({ runStatus: 'Pausado' })
  } catch (error) {
    toast(String(error))
  }
}

export async function runResume() {
  try {
    await api.runResume()
    set({ runStatus: 'A processar vagas…' })
  } catch (error) {
    toast(String(error))
  }
}

export async function runStop() {
  try {
    await api.runStop()
    set({ runStatus: 'A parar…' })
  } catch (error) {
    toast(String(error))
  }
}

export async function queueAction(id: string, action: string) {
  try {
    await api.queueAction(id, action)
    toast(translate(snapshot.lang, action === 'delete' ? 'toast.queue.deleted' : 'toast.queue.updated'))
  } catch (error) {
    toast(String(error))
  }
  void refresh()
}

export async function answerPending(question: string, answer: string, kind: string) {
  try {
    await api.answerPending(question, answer, kind)
    toast(translate(snapshot.lang, 'pending.editor.saved'))
  } catch (error) {
    toast(String(error))
  }
  void refresh()
}

export async function dismissPending(question: string) {
  try {
    await api.dismissPending(question)
  } catch (error) {
    toast(String(error))
  }
  void refresh()
}