import { Info, Plus } from 'lucide-react'

import { Button } from '../../ui/button'
import { Tooltip, TooltipContent, TooltipProvider, TooltipTrigger } from '../../ui/tooltip'
import { Row } from '../parts'

const sides = ['top', 'right', 'bottom', 'left'] as const

export function TooltipSection() {
  return (
    // An app has one of these around everything, in its `main.tsx`.
    <TooltipProvider>
      <p className="pb-2 text-sm text-muted-foreground">
        Point at a button, or move to it with Tab. After the first one shows, its neighbors show
        right away.
      </p>
      <Row label="Sides">
        {sides.map((side) => (
          <Tooltip key={side}>
            <TooltipTrigger render={<Button variant="outline" />}>{side}</TooltipTrigger>
            <TooltipContent side={side}>On the {side}</TooltipContent>
          </Tooltip>
        ))}
      </Row>
      <Row label="A title and a line">
        <Tooltip>
          <TooltipTrigger render={<Button variant="outline" />}>
            <Info data-icon="inline-start" />
            Startup
          </TooltipTrigger>
          <TooltipContent>
            <p className="font-medium">Startup</p>
            <p className="text-muted-foreground">
              What starts with the PC, and how long each one holds it up.
            </p>
            <p className="mt-1 text-warning">Two of them are new.</p>
          </TooltipContent>
        </Tooltip>
      </Row>
      <Row label="A small one">
        <Tooltip>
          <TooltipTrigger render={<Button variant="outline" size="icon" aria-label="Add" />}>
            <Plus />
          </TooltipTrigger>
          <TooltipContent side="bottom" sideOffset={6} className="px-2 py-1 text-xs">
            Add
          </TooltipContent>
        </Tooltip>
      </Row>
    </TooltipProvider>
  )
}
