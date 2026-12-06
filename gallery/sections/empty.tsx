import { Inbox } from 'lucide-react'

import { Button } from '../../ui/button'
import {
  Empty,
  EmptyContent,
  EmptyDescription,
  EmptyHeader,
  EmptyMedia,
  EmptyTitle,
} from '../../ui/empty'
import { Spinner } from '../../ui/spinner'
import { Row } from '../parts'

const sizes = ['size-3', 'size-4', 'size-5', 'size-8'] as const

/** `empty` and `spinner` together, as a page that has nothing yet often has both. */
export function EmptySection() {
  return (
    <div>
      <Row label="Spinner">
        {sizes.map((size) => (
          <Spinner key={size} className={size} />
        ))}
        <Spinner className="text-data" />
        <Button disabled>
          <Spinner />
          Restarting…
        </Button>
      </Row>
      <Row label="Title and text">
        <Empty className="border">
          <EmptyHeader>
            <EmptyTitle>Nothing is slowing this PC down</EmptyTitle>
            <EmptyDescription>
              What’s found shows up here, with <a href="#empty">what it means</a>.
            </EmptyDescription>
          </EmptyHeader>
        </Empty>
      </Row>
      <Row label="While waiting">
        <Empty className="border">
          <EmptyHeader>
            <EmptyMedia>
              <Spinner className="size-5" />
            </EmptyMedia>
            <EmptyTitle>Looking for people nearby</EmptyTitle>
            <EmptyDescription>They’ll appear here.</EmptyDescription>
          </EmptyHeader>
        </Empty>
      </Row>
      <Row label="Every part">
        <Empty className="border">
          <EmptyHeader>
            <EmptyMedia variant="icon">
              <Inbox />
            </EmptyMedia>
            <EmptyTitle>No recordings yet</EmptyTitle>
            <EmptyDescription>A recording keeps what the PC did for a while.</EmptyDescription>
          </EmptyHeader>
          <EmptyContent>
            <Button>Record now</Button>
          </EmptyContent>
        </Empty>
      </Row>
    </div>
  )
}
