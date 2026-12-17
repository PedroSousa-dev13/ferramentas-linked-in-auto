import { AnimatePresence, motion } from 'motion/react'
import type { ReactNode } from 'react'

/** Inspetor lateral — equivalente ao painel direito do egui. */
export function Drawer({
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
        <motion.aside
          key="drawer"
          aria-label={title}
          initial={{ x: 340, opacity: 0.4 }}
          animate={{ x: 0, opacity: 1 }}
          exit={{ x: 340, opacity: 0 }}
          transition={{ type: 'spring', stiffness: 380, damping: 38 }}
          className="frost absolute inset-y-0 right-0 z-20 w-[340px] overflow-y-auto rounded-l-[18px] p-5 shadow-panel"
        >
          <div className="mb-3 flex items-center justify-between gap-2">
            <h2 className="text-[15px] font-semibold text-ink">{title}</h2>
            <button
              type="button"
              onClick={onClose}
              className="rounded-full p-1 text-muted hover:bg-hover hover:text-ink"
              aria-label="Fechar inspetor"
            >
              ✕
            </button>
          </div>
          {children}
        </motion.aside>
      )}
    </AnimatePresence>
  )
}