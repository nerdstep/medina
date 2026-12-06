import { type ComponentType, useState, useSyncExternalStore } from 'react'

import { Button } from '../ui/button'
import type { SectionProps } from './parts'
import { ButtonSection } from './sections/button'
import { TokensSection } from './sections/tokens'

/** The page, top to bottom. A component that moves into `ui/` adds its section here. */
const sections: { id: string; title: string; Body: ComponentType<SectionProps> }[] = [
  { id: 'tokens', title: 'Tokens', Body: TokensSection },
  { id: 'button', title: 'Button', Body: ButtonSection },
]

const systemDark = window.matchMedia('(prefers-color-scheme: dark)')
const watchSystem = (changed: () => void) => {
  systemDark.addEventListener('change', changed)
  return () => systemDark.removeEventListener('change', changed)
}

/** Sets a class on `<html>` straight away, so a section that reads colors sees them. */
function useRootClass(name: string) {
  const [on, setOn] = useState(false)
  const toggle = () => {
    document.documentElement.classList.toggle(name, !on)
    setOn(!on)
  }
  return [on, toggle] as const
}

export function Gallery() {
  // The two ways an app can be: following the system, or always dark.
  const [dark, toggleDark] = useRootClass('dark')
  const [ownAccent, toggleOwnAccent] = useRootClass('own-accent')
  const system = useSyncExternalStore(watchSystem, () => systemDark.matches)
  const look = `${dark || system ? 'dark' : 'light'}, ${ownAccent ? 'own' : 'theme'} accent`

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
        <div className="ml-auto flex items-center gap-2">
          <span className="text-sm text-muted-foreground">{look}</span>
          <Button
            variant="outline"
            size="sm"
            className="aria-pressed:border-ring"
            aria-pressed={dark}
            onClick={toggleDark}
          >
            Always dark
          </Button>
          <Button
            variant="outline"
            size="sm"
            className="aria-pressed:border-ring"
            aria-pressed={ownAccent}
            onClick={toggleOwnAccent}
          >
            Own accent
          </Button>
        </div>
      </header>
      <main className="mx-auto flex max-w-5xl flex-col gap-12 px-6 py-8">
        {sections.map(({ id, title, Body }) => (
          <section key={id} id={id} className="scroll-mt-16">
            <h2 className="mb-3 text-xl">{title}</h2>
            <Body look={look} />
          </section>
        ))}
      </main>
    </div>
  )
}
