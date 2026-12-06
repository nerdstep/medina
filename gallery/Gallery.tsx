import type { ComponentType } from 'react'

import { type ColorScheme, setColorScheme, useColorScheme, useIsDark } from '../lib/color-scheme'
import { Button } from '../ui/button'
import type { SectionProps } from './parts'
import { AlertDialogSection } from './sections/alert-dialog'
import { ButtonSection } from './sections/button'
import { DataSection } from './sections/data'
import { DropdownMenuSection } from './sections/dropdown-menu'
import { EmptySection } from './sections/empty'
import { ShellSection } from './sections/shell'
import { TokensSection } from './sections/tokens'
import { TooltipSection } from './sections/tooltip'

/** The page, top to bottom. A component that moves into `ui/` adds its section here. */
const sections: { id: string; title: string; Body: ComponentType<SectionProps> }[] = [
  { id: 'tokens', title: 'Tokens', Body: TokensSection },
  { id: 'button', title: 'Button', Body: ButtonSection },
  { id: 'dropdown-menu', title: 'Dropdown menu', Body: DropdownMenuSection },
  { id: 'tooltip', title: 'Tooltip', Body: TooltipSection },
  { id: 'alert-dialog', title: 'Alert dialog', Body: AlertDialogSection },
  { id: 'empty', title: 'Empty and spinner', Body: EmptySection },
  { id: 'shell', title: 'Updates and settings', Body: ShellSection },
  { id: 'data', title: 'Measurements', Body: DataSection },
]

const schemes: ColorScheme[] = ['system', 'light', 'dark']

export function Gallery() {
  // The same setting an app has, so the page is light or dark the way an app is.
  const scheme = useColorScheme()
  const look = useIsDark() ? 'dark' : 'light'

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
          <span className="text-sm text-muted-foreground">Theme:</span>
          {schemes.map((choice) => (
            <Button
              key={choice}
              variant="outline"
              size="sm"
              className="capitalize aria-pressed:border-ring"
              aria-pressed={scheme === choice}
              onClick={() => setColorScheme(choice)}
            >
              {choice}
            </Button>
          ))}
        </div>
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
