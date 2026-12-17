import { AnimatePresence, motion } from 'motion/react'

/** Toast único no canto inferior — como no projeto de referência. */
export function Toast({ toast }: { toast: { key: number; message: string } | null }) {
  return (
    <AnimatePresence>
      {toast && (
        <motion.div
          key={toast.key}
          initial={{ y: 24, opacity: 0 }}
          animate={{ y: 0, opacity: 1 }}
          exit={{ y: 12, opacity: 0 }}
          transition={{ duration: 0.22, ease: [0.22, 1, 0.36, 1] }}
          className="pointer-events-none absolute bottom-6 left-1/2 z-50 -translate-x-1/2 rounded-full bg-ink px-4 py-2.5 text-[13px] font-medium text-white shadow-pop"
          role="status"
        >
          {toast.message}
        </motion.div>
      )}
    </AnimatePresence>
  )
}