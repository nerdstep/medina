import { type ComponentType, useState, useSyncExternalStore } from 'react'

import { Button } from '../ui/button'
import type { SectionProps } from './parts'
import { ButtonSection } from './sections/button'
import { DataSection } from './sections/data'
import { TokensSection } from './sections/tokens'

/** The page, top to bottom. A component that moves into `ui/` adds its section here. */
const sections: { id: string; title: string; Body: ComponentType<SectionProps> }[] = [
  { id: 'tokens', title: 'Tokens', Body: TokensSection },
  { id: 'button', title: 'Button', Body: ButtonSection },
  { id: 'data', title: 'Measurements', Body: DataSection },
]

const systemDark = window.matchMedia('(prefers-color-scheme: dark)')
const watchSystem = (changed: () => void) => {
  systemDark.addEventListener('change', changed)
  return () => systemDark.removeEventListener('change', changed)
}

const root = document.documentElement

export function Gallery() {
  // An app follows the system or is always dark. `<html>` is changed straight away, not in an
  // effect, so a section that reads colors sees the new ones.
  const [dark, setDark] = useState(false)
  const system = useSyncExternalStore(watchSystem, () => systemDark.matches)
  const look = dark || system ? 'dark' : 'light'

  const toggleDark = () => {
    root.classList.toggle('dark', !dark)
    setDark(!dark)
  }

  return (
    // The theme is for a window that doesn't scroll. This page does.
    <div className="h-full overflow-y-auto">
      <header className="sticky top-0 z-10 flex flex-wrap items-center gap-x-6 gap-y-2 border-b bg-background px-6 py-3">
        <h1 className="text-lg">Medina</h1>
        <nav className="flex gap-4 text-sm text-muted-foreground">
          {sections.map(({ id, title }) => (
            <a key={id} href={`#${id}`} className="hover:text-foreground">
              {title}
            </a>
          ))}
        </nav>
        <Button
          variant="outline"
          size="sm"
          className="ml-auto aria-pressed:border-ring"
          aria-pressed={dark}
          onClick={toggleDark}
        >
          Always dark
        </Button>
      </header>
      <main className="mx-auto flex max-w-5xl flex-col gap-12 px-6 py-8">
        {sections.map(({ id, title, Body }) => (
          <section key={id} id={id} className="scroll-mt-28">
            <h2 className="mb-3 text-xl">{title}</h2>
            <Body look={look} />
          </section>
        ))}
      </main>
    </div>
  )
}
