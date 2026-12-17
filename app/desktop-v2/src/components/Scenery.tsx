import { AnimatePresence, motion } from 'motion/react'

/**
 * Fundo da app (estética frost do projeto de referência).
 *
 * A geração de fotografias falhou por falta de saldo na API de imagem, por
 * isso os cenários são compositados em CSS — offline, sem licenças. Para
 * usar fotografias CC0 basta deixar os ficheiros em `public/scenes/` e
 * trocar `background` por `url(/scenes/<nome>.jpg) center/cover`.
 */

export type SceneId = 'dawn' | 'dusk'

export const SCENES: { id: SceneId; name: string; background: string }[] = [
  {
    id: 'dawn',
    name: 'Aurora',
    background:
      'radial-gradient(120% 90% at 18% 8%, rgba(255, 236, 204, 0.55) 0%, rgba(255, 236, 204, 0) 55%),' +
      'radial-gradient(100% 80% at 85% 20%, rgba(180, 214, 235, 0.65) 0%, rgba(180, 214, 235, 0) 60%),' +
      'linear-gradient(160deg, #7d9db3 0%, #9db3c2 45%, #c3cbd2 100%)',
  },
  {
    id: 'dusk',
    name: 'Crepúsculo',
    background:
      'radial-gradient(110% 85% at 78% 12%, rgba(216, 199, 232, 0.5) 0%, rgba(216, 199, 232, 0) 55%),' +
      'radial-gradient(95% 75% at 15% 85%, rgba(154, 176, 198, 0.6) 0%, rgba(154, 176, 198, 0) 60%),' +
      'linear-gradient(200deg, #5f7688 0%, #7d93aa 50%, #a9b4c2 100%)',
  },
]

/** Fundo com crossfade lento entre cenários (respeita reduced-motion). */
export function Scenery({ scene }: { scene: SceneId }) {
  const active = SCENES.find((s) => s.id === scene) ?? SCENES[0]
  return (
    <div className="absolute inset-0 overflow-hidden" aria-hidden>
      <AnimatePresence initial={false}>
        <motion.div
          key={active.id}
          className="absolute inset-[-4%]"
          style={{ background: active.background }}
          initial={{ opacity: 0 }}
          animate={{ opacity: 1 }}
          exit={{ opacity: 0 }}
          transition={{ duration: 0.9, ease: [0.22, 1, 0.36, 1] }}
        />
      </AnimatePresence>
      {/* Véu suave para o texto branco do header ficar legível. */}
      <div className="absolute inset-0 bg-gradient-to-b from-[#0b1d24]/18 via-transparent to-[#0b1d24]/22" />
    </div>
  )
}