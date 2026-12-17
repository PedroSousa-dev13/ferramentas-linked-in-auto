import { useState } from 'react'

import { Link } from '../router'
import {
  COLOR_GROUPS,
  DURATIONS,
  EASINGS,
  RADII,
  SHADOWS,
  SPACING,
  TYPE_SCALE,
} from './tokens'

const NAV_ITEMS = [
  { id: 'cores', label: 'Cores' },
  { id: 'tipografia', label: 'Tipografia' },
  { id: 'espaco', label: 'Espaço' },
  { id: 'formas', label: 'Formas' },
  { id: 'movimento', label: 'Movimento' },
] as const

function Section({ id, title, note, children }: { id: string; title: string; note?: string; children: React.ReactNode }) {
  return (
    <section id={id} className="mb-14 scroll-mt-24">
      <h2 className="text-[22px] font-semibold tracking-[-0.01em] text-ink">{title}</h2>
      {note && <p className="mt-1 max-w-[70ch] text-[14px] leading-relaxed text-muted">{note}</p>}
      <div className="mt-5">{children}</div>
    </section>
  )
}

function ColorGroup({ title, note, tokens }: { title: string; note: string; tokens: { name: string; value: string; use: string }[] }) {
  return (
    <div className="mb-8">
      <h3 className="text-[14px] font-medium text-ink">{title}</h3>
      <p className="mt-0.5 max-w-[80ch] text-[13px] leading-relaxed text-muted">{note}</p>
      <div className="mt-3 grid grid-cols-[repeat(auto-fill,minmax(200px,1fr))] gap-3">
        {tokens.map((t) => (
          <div key={t.name} className="flex items-center gap-3 rounded-[12px] border border-line bg-paper p-3 shadow-row">
            <span
              className="size-9 shrink-0 rounded-[10px] border border-line-strong"
              style={{ background: t.value }}
              aria-hidden
            />
            <div className="min-w-0">
              <div className="text-[13px] font-semibold text-ink">{t.name}</div>
              <div className="font-mono text-[11.5px] text-muted">{t.value}</div>
              <div className="truncate text-[12px] text-muted" title={t.use}>{t.use}</div>
            </div>
          </div>
        ))}
      </div>
    </div>
  )
}

export default function StyleGuide() {
  const [active, setActive] = useState<string>('cores')

  return (
    <div className="flex h-full">
      {/* Índice lateral do styleguide. */}
      <nav className="frost w-[210px] shrink-0 overflow-y-auto rounded-r-[18px] p-5">
        <Link to="/" className="mb-5 flex items-center gap-2 text-[13px] font-semibold text-ink no-underline">
          <span className="grid size-6 place-items-center rounded-md bg-inbox text-[12px] font-bold text-white">in</span>
          Voltar ao app
        </Link>
        <div className="mb-2 text-[12.5px] font-semibold uppercase tracking-[0.08em] text-muted">Design system</div>
        <ul className="space-y-0.5">
          {NAV_ITEMS.map((item) => (
            <li key={item.id}>
              <a
                href={`#${item.id}`}
                onClick={() => setActive(item.id)}
                className={`block rounded-[10px] px-2.5 py-1.5 text-[13.5px] no-underline ${
                  active === item.id ? 'bg-active font-semibold text-ink' : 'text-muted hover:bg-hover'
                }`}
              >
                {item.label}
              </a>
            </li>
          ))}
        </ul>
      </nav>

      {/* Conteúdo. */}
      <main className="min-w-0 flex-1 overflow-y-auto px-8 py-10">
        <header className="mb-10">
          <h1 className="text-[30px] font-semibold leading-none tracking-[-0.01em] text-photo">Design system</h1>
          <p className="mt-2 max-w-[80ch] text-[14px] text-photo">
            Tokens da UI v2. Fonte de verdade: <code className="font-mono text-[13px]">src/styles.css</code> (@theme) +{' '}
            <code className="font-mono text-[13px]">src/styleguide/tokens.ts</code>. Estética do projeto de referência
            freebuff, com o hue primário em azul LinkedIn.
          </p>
        </header>

        <div className="mx-auto max-w-[860px] rounded-[18px] bg-paper/95 p-8 shadow-panel">
          <Section id="cores" title="Cores" note="Neutros, hue da marca e semânticos. Versões -ink passam AA sobre branco.">
            {COLOR_GROUPS.map((g) => (
              <ColorGroup key={g.title} {...g} />
            ))}
          </Section>

          <Section id="tipografia" title="Tipografia" note="Escala de texto em px, peso e entrelinha. Fonte: stack de sistema (Segoe UI Variable).">
            <div className="overflow-hidden rounded-[12px] border border-line">
              <table className="w-full border-collapse text-left">
                <thead>
                  <tr className="border-b border-line bg-hover text-[12px] uppercase tracking-[0.06em] text-muted">
                    <th className="px-4 py-2 font-semibold">Amostra</th>
                    <th className="px-4 py-2 font-semibold">px / peso</th>
                    <th className="px-4 py-2 font-semibold">Uso</th>
                  </tr>
                </thead>
                <tbody>
                  {TYPE_SCALE.map((t) => (
                    <tr key={t.use} className="border-b border-line last:border-0">
                      <td className="px-4 py-3">
                        <span
                          className="block truncate text-ink"
                          style={{ fontSize: t.size, fontWeight: t.weight, lineHeight: t.leading }}
                        >
                          {t.sample}
                        </span>
                      </td>
                      <td className="px-4 py-3 font-mono text-[12.5px] text-muted">
                        {t.size} / {t.weight} · {t.leading}
                      </td>
                      <td className="px-4 py-3 text-[13px] text-muted">{t.use}</td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          </Section>

          <Section id="espaco" title="Espaço" note="Escala de espaçamento (px).">
            <div className="flex flex-wrap items-end gap-5">
              {SPACING.map((s) => (
                <div key={s} className="flex flex-col items-center gap-1.5">
                  <span className="w-2 rounded-sm bg-inbox" style={{ height: s, minHeight: 2 }} aria-hidden />
                  <span className="font-mono text-[11.5px] text-muted">{s}</span>
                </div>
              ))}
            </div>
          </Section>

          <Section id="formas" title="Formas" note="Raios e sombras.">
            <div className="grid gap-6 md:grid-cols-2">
              <div>
                <h3 className="mb-2 text-[13px] font-semibold text-ink">Raios</h3>
                <div className="space-y-2">
                  {RADII.map((r) => (
                    <div key={r.name} className="flex items-center gap-3 text-[13px]">
                      <span
                        className="grid h-12 w-16 shrink-0 place-items-center border border-line-strong bg-hover text-[11px] text-muted"
                        style={{ borderRadius: r.value }}
                      >
                        {r.value}
                      </span>
                      <span>
                        <span className="font-mono text-[12px] text-ink">{r.name}</span>
                        <span className="block text-[12px] text-muted">{r.use}</span>
                      </span>
                    </div>
                  ))}
                </div>
              </div>
              <div>
                <h3 className="mb-2 text-[13px] font-semibold text-ink">Sombras</h3>
                <div className="space-y-3">
                  {SHADOWS.map((s) => (
                    <div key={s.name}>
                      <div className="h-12 rounded-[12px] border border-line bg-paper" style={{ boxShadow: s.value }} />
                      <div className="mt-1 font-mono text-[12px] text-ink">{s.name}</div>
                      <div className="text-[12px] text-muted">{s.use}</div>
                    </div>
                  ))}
                </div>
              </div>
            </div>
          </Section>

          <Section id="movimento" title="Movimento" note="Durações e easings — espelhados em src/lib/motion.ts para animações JS.">
            <div className="grid gap-6 md:grid-cols-2">
              <div>
                <h3 className="mb-2 text-[13px] font-semibold text-ink">Durações</h3>
                <table className="w-full border-collapse text-left text-[13px]">
                  <tbody>
                    {DURATIONS.map((d) => (
                      <tr key={d.name} className="border-b border-line last:border-0">
                        <td className="py-2 pr-3 font-mono text-[12.5px] text-ink">{d.ms} ms</td>
                        <td className="py-2 pr-3 font-mono text-[12px] text-muted">{d.name}</td>
                        <td className="py-2 text-[12.5px] text-muted">{d.use}</td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              </div>
              <div>
                <h3 className="mb-2 text-[13px] font-semibold text-ink">Easings</h3>
                <div className="space-y-3">
                  {EASINGS.map((e) => (
                    <div key={e.name} className="flex items-center gap-3">
                      <span
                        className="size-8 rounded-full bg-inbox"
                        style={{ animation: `float 1.6s ${e.value === 'linear' ? 'linear' : 'ease-in-out'} infinite alternate` }}
                        aria-hidden
                      />
                      <span>
                        <span className="block font-mono text-[12px] text-ink">{e.name}</span>
                        <span className="block font-mono text-[11.5px] text-muted">{e.value}</span>
                        <span className="block text-[12px] text-muted">{e.use}</span>
                      </span>
                    </div>
                  ))}
                </div>
              </div>
            </div>
          </Section>
        </div>
      </main>
    </div>
  )
}