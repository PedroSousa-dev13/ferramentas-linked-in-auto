import type { AppState, HistoryResponse, QueueResponse, Stats } from './tauri'

/**
 * Estado de exemplo para desenvolvimento no browser (sem o shell Tauri).
 * Usado só quando `import.meta.env.DEV` e não existe ponte Tauri — nunca em
 * produção. Permite fazer QA visual das vistas sem compilar o shell.
 */
export function mockState(): AppState {
  const lang = new URLSearchParams(window.location.search).get('lang') === 'en' ? 'English' : 'Português'
  const now = new Date()
  const iso = (minutesAgo: number) => new Date(now.getTime() - minutesAgo * 60_000).toISOString()
  const day = (offset: number) => {
    const d = new Date(now.getTime() - offset * 86_400_000)
    return d.toISOString().slice(0, 10)
  }

  const queue = [
    { status: 'Sent', title: 'Product Manager', company: 'Acme', location: 'Lisboa', ago: 5, dur: 96_000 },
    { status: 'DryRun', title: 'Backend Engineer (Rust)', company: 'Byteflow', location: 'Porto', ago: 42, dur: 71_000 },
    { status: 'NeedsAnswers', title: 'Frontend Developer', company: 'Nuvens', location: 'Remoto', ago: 90, dur: 34_000 },
    { status: 'Listed', title: 'Data Analyst', company: 'Maré', location: 'Braga', ago: 150, dur: 0 },
    { status: 'Failed', title: 'DevOps Engineer', company: 'Cais', location: 'Setúbal', ago: 220, dur: 12_000 },
    { status: 'Skipped', title: 'Designer Gráfico', company: 'Rosa', location: 'Faro', ago: 300, dur: 0 },
  ].map((item) => ({
    status: item.status as AppState['queue'][number]['status'],
    record: {
      timestamp: iso(item.ago),
      job_id: `job-${item.ago}`,
      title: item.title,
      company: item.company,
      location: item.location,
      country: 'Portugal',
      url: 'https://www.linkedin.com/jobs/view/0000000000/',
      status: item.status === 'Sent' ? 'SENT' : item.status === 'DryRun' ? 'DRY_RUN' : item.status === 'NeedsAnswers' ? 'NEEDS_ANSWERS' : item.status === 'Listed' ? 'LISTED' : item.status === 'Failed' ? 'FAILED' : 'SKIPPED_NO_EASY_APPLY',
      note: item.status === 'NeedsAnswers' ? 'pergunta sem resposta' : '',
      duration_ms: item.dur,
    },
  }))

  return {
    version: '0.1.0-mock',
    running: false,
    dataDir: 'C:\\Users\\exemplo\\AppData\\Local\\LinkedInAutoApply',
    config: {
      dry_run: true,
      list_only: false,
      max_applications_per_day: 10,
      application_interval_ms: 900_000,
      min_delay_ms: 45_000,
      max_delay_ms: 120_000,
      auto_searches: true,
      remote_only: false,
      keywords: ['backend', 'product manager'],
      searches: [],
      city: 'Porto',
      postal_code: '4000-000',
      country: 'Portugal',
      language: lang,
      resume_path: 'C:\\Users\\exemplo\\Documents\\cv.pdf',
      search_profiles: [
        { name: 'Porto backend', keywords: ['backend'], searches: [], auto_searches: true, remote_only: false, city: 'Porto', postal_code: '4000-000' },
      ],
    },
    profile: {
      answers: [
        { matches: ['first name', 'primeiro nome'], value: 'Pedro' },
        { matches: ['last name', 'sobrenome'], value: 'Sousa' },
        { matches: ['email', 'e-mail'], value: 'pedro@exemplo.pt' },
        { matches: ['phone', 'telefone'], value: '+351 912 345 678' },
      ],
      choices: [{ matches: ['autorizacao', 'authorization'], value: 'Sim' }],
      skip_keywords: ['estágio'],
    },
    pending: {
      count: 2,
      items: [
        {
          question: 'Quantos anos de experiência tens com Rust?',
          kind: 'text',
          job_id: 'job-1',
          title: 'Backend Engineer (Rust)',
          company: 'Byteflow',
          url: 'https://www.linkedin.com/jobs/view/1/',
          created_at: iso(120),
        },
        {
          question: 'Precisas de visto para trabalhar?',
          kind: 'choice',
          job_id: 'job-2',
          title: 'Frontend Developer',
          company: 'Nuvens',
          url: 'https://www.linkedin.com/jobs/view/2/',
          created_at: iso(60),
        },
      ],
    },
    today: { sent: 3, dryRun: 1, skipped: 4, needsAnswers: 2 },
    week: [0, 1, 3, 2, 4, 3, 5].map((count, i) => ({ day: day(6 - i), label: String(new Date(day(6 - i)).getUTCDate()), count })),
    queue,
    browsers: [
      { name: 'Brave', path: 'C:\\Program Files\\BraveSoftware\\Brave-Browser\\Application\\brave.exe' },
      { name: 'Chrome', path: 'C:\\Program Files\\Google\\Chrome\\Application\\chrome.exe' },
    ],
    defaultBrowser: 'Brave',
    realProfile: 'C:\\Users\\exemplo\\AppData\\Local\\BraveSoftware\\Brave-Browser\\User Data\\Default',
    readiness: {
      steps: [
        { key: 'PaisIdioma', done: true },
        { key: 'DadosCv', done: true },
        { key: 'Pesquisas', done: true },
        { key: 'Respostas', done: false },
        { key: 'Validacao', done: false },
      ],
    },
    personal: {
      first_name: 'Pedro',
      last_name: 'Sousa',
      email: 'pedro@exemplo.pt',
      phone: '+351 912 345 678',
      resume_path: 'C:\\Users\\exemplo\\Documents\\cv.pdf',
    },
  }
}

/** Fila de exemplo para `queue_list` (filtros e pesquisa como no core). */
export function mockQueueList(filter?: string, query?: string): QueueResponse {
  const state = mockState()
  const matches: Record<string, string> = {
    all: 'all',
    review: 'NeedsAnswers',
    sent: 'Sent',
    listed: 'Listed',
    skipped: 'Skipped',
    failed: 'Failed',
  }
  const wanted = matches[filter ?? 'all'] ?? 'all'
  const q = (query ?? '').trim().toLowerCase()
  const items = state.queue.filter((item) => {
    const byFilter = wanted === 'all' || item.status === wanted
    const byQuery =
      q.length === 0 ||
      `${item.record.title} ${item.record.company} ${item.record.location}`.toLowerCase().includes(q)
    return byFilter && byQuery
  })
  const counts: Record<string, number> = {}
  for (const [key, value] of Object.entries(matches)) {
    counts[key] =
      value === 'all' ? state.queue.length : state.queue.filter((i) => i.status === value).length
  }
  return { items, counts }
}

/** Estatísticas de exemplo. */
export function mockStats(): Stats {
  const queue = mockState().queue
  const by = (status: string) => queue.filter((i) => i.record.status === status).length
  return {
    total: queue.length,
    sent: by('SENT'),
    dry_run: by('DRY_RUN'),
    listed: by('LISTED'),
    needs_answers: by('NEEDS_ANSWERS'),
    failed: by('FAILED'),
    skipped: { SKIPPED_NO_EASY_APPLY: 1, SKIPPED_ALREADY_APPLIED: 1 },
    skipped_total: 2,
    success_rate: 3 / 4,
  }
}

/** Histórico de exemplo (2 dias). */
export function mockHistory(): HistoryResponse {
  const state = mockState()
  const half = Math.ceil(state.queue.length / 2)
  const today = new Date().toISOString().slice(0, 10)
  const yesterday = new Date(Date.now() - 86_400_000).toISOString().slice(0, 10)
  return {
    days: [
      { day: today, records: state.queue.slice(0, half).map((i) => i.record) },
      { day: yesterday, records: state.queue.slice(half).map((i) => i.record) },
    ],
  }
}