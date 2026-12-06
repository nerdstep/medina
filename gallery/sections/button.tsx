import { ChevronDown, Plus } from 'lucide-react'

import { Button } from '../../ui/button'
import { Row } from '../parts'

const variants = ['default', 'outline', 'secondary', 'ghost', 'destructive', 'link'] as const
const sizes = ['xs', 'sm', 'default', 'lg'] as const
const iconSizes = ['icon-xs', 'icon-sm', 'icon', 'icon-lg'] as const

export function ButtonSection() {
  return (
    <div>
      <p className="pb-2 text-sm text-muted-foreground">
        Point at a button for its hover state, and press Tab for its focus ring.
      </p>
      <Row label="Variants">
        {variants.map((variant) => (
          <Button key={variant} variant={variant}>
            {variant}
          </Button>
        ))}
      </Row>
      <Row label="Disabled">
        {variants.map((variant) => (
          <Button key={variant} variant={variant} disabled>
            {variant}
          </Button>
        ))}
      </Row>
      <Row label="Expanded">
        {variants.map((variant) => (
          <Button key={variant} variant={variant} aria-expanded="true">
            {variant}
          </Button>
        ))}
      </Row>
      <Row label="Invalid">
        {variants.map((variant) => (
          <Button key={variant} variant={variant} aria-invalid="true">
            {variant}
          </Button>
        ))}
      </Row>
      <Row label="Sizes">
        {sizes.map((size) => (
          <Button key={size} variant="outline" size={size}>
            {size}
          </Button>
        ))}
      </Row>
      <Row label="With an icon">
        {sizes.map((size) => (
          <Button key={size} size={size}>
            <Plus data-icon="inline-start" />
            Add
          </Button>
        ))}
        <Button variant="outline">
          Open
          <ChevronDown data-icon="inline-end" />
        </Button>
      </Row>
      <Row label="Icon only">
        {iconSizes.map((size) => (
          <Button key={size} variant="outline" size={size} aria-label={`Add, ${size}`}>
            <Plus />
          </Button>
        ))}
      </Row>
    </div>
  )
}
