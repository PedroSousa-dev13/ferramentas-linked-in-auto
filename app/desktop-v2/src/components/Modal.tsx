import { AnimatePresence, motion } from 'motion/react'
import type { ReactNode } from 'react'

/** Modal centrado — equivalente aos diálogos do egui (Ritmo, Idioma/País). */
export function Modal({
  open,
  title,
  onClose,
  children,
}: {
  open: boolean
  title: string
  onClose: () => void
  children: ReactNode
}) {
  return (
    <AnimatePresence>
      {open && (
        <motion.div
          key="scrim"
          className="fixed inset-0 z-40 grid place-items-center bg-[#0b1d24]/35 p-6"
          initial={{ opacity: 0 }}
          animate={{ opacity: 1 }}
          exit={{ opacity: 0 }}
          transition={{ duration: 0.15 }}
          onClick={onClose}
        >
          <motion.div
            role="dialog"
            aria-label={title}
            initial={{ y: 18, opacity: 0, scale: 0.98 }}
            animate={{ y: 0, opacity: 1, scale: 1 }}
            exit={{ y: 12, opacity: 0, scale: 0.98 }}
            transition={{ type: 'spring', stiffness: 380, damping: 34 }}
            onClick={(event) => event.stopPropagation()}
            className="frost w-full max-w-[440px] rounded-[22px] p-6 shadow-panel"
          >
            <div className="mb-4 flex items-center justify-between">
              <h2 className="text-[20px] font-semibold tracking-[-0.01em] text-ink">{title}</h2>
              <button
                type="button"
                onClick={onClose}
                className="rounded-full p-1 text-muted hover:bg-hover hover:text-ink"
                aria-label="Fechar"
              >
                ✕
              </button>
            </div>
            {children}
          </motion.div>
        </motion.div>
      )}
    </AnimatePresence>
  )
}