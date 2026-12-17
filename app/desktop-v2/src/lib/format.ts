/** Formatação partilhada (fora dos componentes, para o HMR funcionar). */

/** Duração `1m 05s` (ou `—` quando não houve medição). */
export function formatDuration(ms: number): string {
  const secs = Math.floor(ms / 1000)
  if (secs === 0) return '—'
  if (secs < 60) return `${secs}s`
  return `${Math.floor(secs / 60)}m ${String(secs % 60).padStart(2, '0')}s`
}

/** Valor de um campo do perfil (as respostas guardadas são a fonte). */
export function profileValue(profile: unknown, keys: string[]): string {
  const answers =
    (profile as { answers?: { matches?: string[]; value?: string }[] } | undefined)?.answers ?? []
  const wanted = keys.map((k) => k.toLowerCase())
  const found = answers.find((a) => (a.matches ?? []).some((m) => wanted.includes(m.toLowerCase())))
  return found?.value ?? ''
}