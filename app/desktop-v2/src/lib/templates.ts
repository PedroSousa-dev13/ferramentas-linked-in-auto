/** Espelho de `templates.rs` do core: variáveis `{{token}}` e limite de 300. */

export const CHAR_LIMIT = 300

export type TemplateVar = { token: string; hint: string }

export const TEMPLATE_VARS: TemplateVar[] = [
  { token: '{{first_name}}', hint: 'Primeiro nome' },
  { token: '{{last_name}}', hint: 'Sobrenome' },
  { token: '{{phone}}', hint: 'Telefone' },
  { token: '{{email}}', hint: 'Email' },
  { token: '{{link}}', hint: 'Link' },
]

/** Chaves de match por variável — iguais às do egui (`ui.rs`). */
const KEYS: Record<string, string[]> = {
  first_name: ['first name', 'primeiro nome'],
  last_name: ['last name', 'sobrenome', 'ultimo nome', 'último nome'],
  phone: ['phone', 'telefone', 'celular', 'mobile', 'whatsapp'],
  email: ['email', 'e-mail'],
  link: ['linkedin', 'portfolio', 'github', 'site'],
}

export function profileValue(profile: unknown, keys: string[]): string {
  const answers =
    (profile as { answers?: { matches?: string[]; value?: string }[] } | undefined)?.answers ?? []
  const wanted = keys.map((k) => k.toLowerCase())
  const found = answers.find((a) => (a.matches ?? []).some((m) => wanted.includes(m.toLowerCase())))
  return found?.value ?? ''
}

/** Substitui `{{token}}` pelos valores do perfil; desconhecidos ficam iguais. */
export function fillTemplate(text: string, profile: unknown): string {
  let out = text
  for (const [token, keys] of Object.entries(KEYS)) {
    const value = profileValue(profile, keys)
    if (value.trim().length === 0) continue
    out = out.split(`{{${token}}}`).join(value)
  }
  return out
}

export function charCount(text: string): number {
  return text.length
}

export function remaining(text: string): number {
  return Math.max(0, CHAR_LIMIT - charCount(text))
}