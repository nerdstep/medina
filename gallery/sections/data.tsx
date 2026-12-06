import { Button } from '../../ui/button'
import { Row } from '../parts'

// Made-up readings, drawn as lines.
const line = [18, 22, 20, 31, 28, 44, 39, 52, 47, 61, 58, 49]
const plot = (ys: number[]) => ys.map((y, x) => `${x * 16},${64 - y}`).join(' ')
const points = plot(line)
const second = plot([40, 36, 41, 33, 37, 28, 31, 24, 27, 19, 22, 25])
const third = plot([12, 19, 15, 22, 18, 14, 21, 17, 13, 20, 16, 12])

/** The `data` color at work, next to the colors it has to be told apart from. */
export function DataSection() {
  return (
    <div>
      <p className="pb-2 text-sm text-muted-foreground">
        `data` is for measurements, so `primary` can keep meaning “press this”. They have to look
        different at a glance, and neither may pass for a status color.
      </p>
      <Row label="Beside buttons">
        <Button>Start</Button>
        <Button variant="secondary">Later</Button>
        <Button variant="outline">Details</Button>
        <span className="font-heading text-2xl text-data tabular-nums">62%</span>
        <span className="text-sm text-data">3.2 GB free</span>
      </Row>
      <Row label="A gauge">
        <div className="h-2 w-64 overflow-hidden rounded-full bg-muted">
          <div className="h-full w-[62%] rounded-full bg-data" />
        </div>
        <div className="h-2 w-64 overflow-hidden rounded-full bg-muted">
          <div className="h-full w-[62%] rounded-full bg-primary" />
        </div>
        <span className="text-sm text-muted-foreground">`data`, then `primary`</span>
      </Row>
      <Row label="A line">
        <svg viewBox="0 0 176 64" className="h-16 w-44" role="img" aria-label="A reading over time">
          <polyline points={points} fill="none" className="stroke-data" strokeWidth="2" />
        </svg>
        <div className="rounded-lg border border-data/50 bg-card px-3 py-2 text-sm">
          A card with a `data` border
        </div>
      </Row>
      <Row label="The spare colors">
        <svg viewBox="0 0 176 64" className="h-16 w-44" role="img" aria-label="Three readings">
          <polyline points={points} fill="none" className="stroke-data" strokeWidth="2" />
          <polyline points={second} fill="none" className="stroke-violet" strokeWidth="2" />
          <polyline points={third} fill="none" className="stroke-magenta" strokeWidth="2" />
        </svg>
        <span className="text-sm text-data">data</span>
        <span className="text-sm text-violet">violet</span>
        <span className="text-sm text-magenta">magenta</span>
        <span className="text-sm text-muted-foreground">for one more thing to tell apart</span>
      </Row>
      <Row label="Beside status">
        <span className="text-sm text-data">data</span>
        <span className="text-sm text-primary">primary</span>
        <span className="text-sm text-success">success</span>
        <span className="text-sm text-warning">warning</span>
        <span className="text-sm text-destructive">destructive</span>
      </Row>
    </div>
  )
}
