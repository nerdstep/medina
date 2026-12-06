import { useEffect, useRef } from 'react'

import { Row, type SectionProps } from '../parts'

const colors = [
  'background',
  'foreground',
  'card',
  'card-foreground',
  'popover',
  'popover-foreground',
  'primary',
  'primary-foreground',
  'secondary',
  'secondary-foreground',
  'muted',
  'muted-foreground',
  'accent',
  'accent-foreground',
  'destructive',
  'border',
  'input',
  'ring',
  'success',
  'warning',
  'data',
  'violet',
  'magenta',
  'scrollbar-thumb',
  'scrollbar-thumb-hover',
]

// Written out, so Tailwind finds each class.
const radii = [
  ['sm', 'rounded-sm'],
  ['md', 'rounded-md'],
  ['lg', 'rounded-lg'],
  ['xl', 'rounded-xl'],
  ['2xl', 'rounded-2xl'],
  ['3xl', 'rounded-3xl'],
  ['4xl', 'rounded-4xl'],
]

const hex = (rgb: string) =>
  `#${(rgb.match(/\d+/g) ?? [])
    .slice(0, 3)
    .map((part) => Number(part).toString(16).padStart(2, '0'))
    .join('')}`

/** A color token, with the color it works out to right now. */
function Swatch({ name }: { name: string }) {
  const box = useRef<HTMLDivElement>(null)
  const value = useRef<HTMLElement>(null)

  // A token is a `light-dark()` pair, so its color is read from an element that uses it.
  useEffect(() => {
    if (box.current && value.current) {
      value.current.textContent = hex(getComputedStyle(box.current).backgroundColor)
    }
  }, [])

  return (
    <div className="flex items-center gap-3">
      <div
        ref={box}
        className="size-10 shrink-0 rounded-md border"
        style={{ backgroundColor: `var(--${name})` }}
      />
      <div className="min-w-0 text-sm">
        <div className="truncate">{name}</div>
        <code ref={value} className="font-mono text-xs text-muted-foreground" />
      </div>
    </div>
  )
}

export function TokensSection({ look }: SectionProps) {
  return (
    <div>
      <div className="grid grid-cols-[repeat(auto-fill,minmax(13rem,1fr))] gap-4 pb-4">
        {colors.map((name) => (
          // A new look makes each one again, so it reads its color again.
          <Swatch key={`${name}, ${look}`} name={name} />
        ))}
      </div>
      <Row label="Radius">
        {radii.map(([name, rounded]) => (
          <div
            key={name}
            className={`flex size-14 items-center justify-center border bg-card text-xs text-muted-foreground ${rounded}`}
          >
            {name}
          </div>
        ))}
      </Row>
      <Row label="Heading">
        <span className="font-heading text-2xl">Oxanium, for headings</span>
      </Row>
      <Row label="Text">
        <span className="font-sans">DM Sans, for everything else</span>
      </Row>
      <Row label="Mono">
        <span className="font-mono text-sm">Cascadia Mono 0123456789</span>
      </Row>
    </div>
  )
}
