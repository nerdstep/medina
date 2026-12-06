import type { ReactNode } from 'react'

/** What every section gets. `look` changes when the colors do, for a section that reads them. */
export interface SectionProps {
  look: string
}

/** One line of examples, with what they show on the left. */
export function Row({ label, children }: { label: string; children: ReactNode }) {
  return (
    <div className="grid grid-cols-[8rem_1fr] items-center gap-4 border-b py-3 last:border-b-0">
      <div className="text-sm text-muted-foreground">{label}</div>
      <div className="flex flex-wrap items-center gap-3">{children}</div>
    </div>
  )
}
