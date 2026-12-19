import { invoke } from '@tauri-apps/api/core'
import { listen, type UnlistenFn } from '@tauri-apps/api/event'
import { mockHistory, mockQueueList, mockState, mockStats } from './mock'

/**
 * Ponte invoke→mock: fora do shell Tauri (QA no browser, dev), os comandos
 * caem no estado de exemplo em vez de rebentar. Em produção ou com a ponte
 * presente, o erro propaga-se normalmente.
 */
async function bridge<T>(real: () => Promise<T>, fallback: () => T): Promise<T> {
  try {
    return await real()
  } catch (error) {
    if (import.meta.env.DEV && !('__TAURI_INTERNALS__' in window)) return fallback()
    throw error
  }
}

// ── Tipos do snapshot do core ───────────────────────────────────────────────

export type QueueStatus = 'Sent' | 'DryRun' | 'Listed' | 'NeedsAnswers' | 'Skipped' | 'Failed'

export type LogRecord = {
  timestamp: string
  job_id: string
  title: string
  company: string
  location: string
  country: string
  url: string
  status: string
  note: string
  duration_ms: number
}

export type QueueItem = { record: LogRecord; status: QueueStatus }

export type PendingQuestion = {
  question: string
  kind: string
  job_id: string
  title: string
  company: string
  url: string
  created_at: string
}

/** Config e Profile viajam como JSON do core (`config.rs`/`profile.rs`).
 *  Os campos conhecidos ficam tipados; o resto passa como desconhecido. */
export type Answer = { matches: string[]; value: string }

export type Config = Record<string, unknown> & {
  launch_browser?: boolean
  cdp_port?: number
  browser_path?: string
  profile_directory?: string
  searches?: string[]
  keywords?: string[]
  auto_searches?: boolean
  remote_only?: boolean
  max_pages_per_search?: number
  max_applications_per_day?: number
  min_delay_ms?: number
  max_delay_ms?: number
  dry_run?: boolean
  list_only?: boolean
  log_file?: string
  screenshot_on_error?: boolean
  resume_path?: string
  application_interval_ms?: number
  language?: string
  theme?: string
  country?: string
  city?: string
  postal_code?: string
  search_profiles?: SearchProfile[]
  skip_already_listed?: boolean
}

export type SearchProfile = {
  name: string
  keywords: string[]
  searches: string[]
  auto_searches: boolean
  remote_only: boolean
  city: string
  postal_code: string
}

export type Profile = Record<string, unknown> & {
  answers?: Answer[]
  choices?: Answer[]
  skip_keywords?: string[]
}

export type TodayCounts = { sent: number; dryRun: number; skipped: number; needsAnswers: number }

export type DayBar = { day: string; label: string; count: number }

export type ReadinessStep = { key: string; done: boolean }

export type Readiness = { steps: ReadinessStep[] }

export type PersonalFields = {
  first_name: string
  last_name: string
  email: string
  phone: string
  resume_path: string
}

export type BrowserInfo = { name: string; path: string }

export type AppState = {
  version: string
  running: boolean
  dataDir: string
  config: Config
  profile: Profile
  pending: { count: number; items: PendingQuestion[] }
  today: TodayCounts
  week: DayBar[]
  queue: QueueItem[]
  readiness: Readiness
  personal: PersonalFields
  /** Browsers instalados, por ordem de preferência (para escolher). */
  browsers: BrowserInfo[]
  /** Nome do browser predefinido do utilizador (associação URL do Windows), se detetado. */
  defaultBrowser: string | null
  /** Perfil real do browser escolhido (onde vivem as sessões), se existir. */
  realProfile: string | null
}

export type ValidationResult = { ok: boolean; errors: string[]; details: string }

export type QueueResponse = { items: QueueItem[]; counts: Record<string, number> }

// ── Comandos ────────────────────────────────────────────────────────────────

export const api = {
  getState: () => bridge(() => invoke<AppState>('get_state'), mockState),
  validate: () =>
    bridge(() => invoke<ValidationResult>('validate'), () => ({
      ok: false,
      errors: ['mock: sem shell Tauri'],
      details: 'mock',
    })),
  queueList: (filter?: string, query?: string) =>
    bridge(() => invoke<QueueResponse>('queue_list', { filter, query }), () => mockQueueList(filter, query)),
  saveConfig: (config: Config) => invoke<void>('save_config', { config }),
  saveProfile: (profile: Profile) => invoke<void>('save_profile', { profile }),
  savePending: (items: PendingQuestion[]) => invoke<void>('save_pending', { items }),
  openDataDir: () => invoke<void>('open_data_dir'),
  pickResume: () => invoke<string | null>('pick_resume'),
  runStart: () => invoke<void>('run_start'),
  runPause: () => invoke<void>('run_pause'),
  runResume: () => invoke<void>('run_resume'),
  runStop: () => invoke<void>('run_stop'),
  queueAction: (id: string, action: string) => invoke<void>('queue_action', { id, action }),
  openJob: (url: string) => invoke<void>('open_job', { url }),
  answerPending: (question: string, answer: string, kind: string) =>
    invoke<void>('answer_pending', { question, answer, kind }),
  dismissPending: (question: string) => invoke<void>('dismiss_pending', { question }),
  savePersonal: (fields: PersonalFields) =>
    invoke<void>('save_personal', {
      first_name: fields.first_name,
      last_name: fields.last_name,
      email: fields.email,
      phone: fields.phone,
      resume_path: fields.resume_path,
    }),
  catalog: () =>
    bridge(
      () => invoke<Catalog>('catalog'),
      () => ({
        countries: [
          { name: 'Portugal', dial_code: '+351', postal_hint: '0000-000' },
          { name: 'Brasil', dial_code: '+55', postal_hint: '00000-000' },
          { name: 'Espanha', dial_code: '+34', postal_hint: '00000' },
        ],
        languages: ['Português', 'English'],
      }),
    ),
  setLocale: (language: string, country: string) => invoke<void>('set_locale', { language, country }),
  stats: () => bridge(() => invoke<Stats>('stats'), mockStats),
  history: () => bridge(() => invoke<HistoryResponse>('history'), mockHistory),
  exportDay: (day: string) => invoke<string>('export_day', { day }),
}

export type Catalog = { countries: { name: string; dial_code: string; postal_hint: string }[]; languages: string[] }

export type Stats = {
  total: number
  sent: number
  dry_run: number
  listed: number
  needs_answers: number
  failed: number
  skipped: Record<string, number>
  skipped_total: number
  success_rate: number
}

export type HistoryResponse = { days: { day: string; records: LogRecord[] }[] }

// ── Eventos (emit do runner Rust) ───────────────────────────────────────────

export const onLog = (cb: (lines: string[]) => void): Promise<UnlistenFn> =>
  listen<{ lines: string[] }>('log', (e) => cb(e.payload.lines))

export const onRunStatus = (cb: (status: string) => void): Promise<UnlistenFn> =>
  listen<{ status: string }>('run-status', (e) => cb(e.payload.status))

export const onProgress = (cb: (p: { current: number; total: number; label: string }) => void): Promise<UnlistenFn> =>
  listen<{ current: number; total: number; label: string }>('progress', (e) => cb(e.payload))

export const onSentCount = (cb: (count: number) => void): Promise<UnlistenFn> =>
  listen<{ count: number }>('sent-count', (e) => cb(e.payload.count))

export const onPendingQuestion = (cb: (q: PendingQuestion) => void): Promise<UnlistenFn> =>
  listen<PendingQuestion>('pending-question', (e) => cb(e.payload))

export const onRunFinished = (cb: (status: string) => void): Promise<UnlistenFn> =>
  listen<{ status?: string }>('run-finished', (e) => cb(e.payload?.status ?? ''))