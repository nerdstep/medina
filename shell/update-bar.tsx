import { useState } from 'react'

import { cn } from '../lib/utils'
import { Button } from '../ui/button'
import { Spinner } from '../ui/spinner'

/**
 * A downloaded update, for the top of the window until the person restarts into it. The app
 * shows it while it has an update ready.
 */
export function UpdateBar({
  name,
  version,
  onInstall,
  onWhatsNew,
  className,
}: {
  /** The app's name. */
  name: string
  /** The version that's ready. */
  version: string
  /**
   * Installs the update. When that works, the app quits and comes back as the new version, so
   * this is only still here when it failed. The app shows why, and doesn't reject.
   */
  onInstall: () => Promise<unknown>
  /** Opens the release's notes in the browser. */
  onWhatsNew: () => void
  className?: string
}) {
  const [restarting, setRestarting] = useState(false)

  const install = async () => {
    setRestarting(true)
    try {
      await onInstall()
    } finally {
      setRestarting(false)
    }
  }

  return (
    <output className={cn('flex items-center gap-3 border-b bg-card px-4 py-2 text-sm', className)}>
      <span className="flex-1">
        {name} {version} is ready.{' '}
        <Button variant="link" className="h-auto p-0" onClick={onWhatsNew}>
          What’s new
        </Button>
      </span>
      <Button size="sm" disabled={restarting} onClick={() => void install()}>
        {restarting && <Spinner />}
        {restarting ? 'Restarting…' : 'Restart to update'}
      </Button>
    </output>
  )
}
