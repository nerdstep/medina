import { useState } from 'react'

import { DropdownMenuCheckboxItem, DropdownMenuItem } from '../ui/dropdown-menu'

// Items for an app's own settings menu. Each goes inside a `DropdownMenuContent`. The menus
// differ too much to share, so the app decides which items it has, and in which order.

interface Toggle {
  /** Whether it's on, or null while the app doesn't know yet. */
  checked: boolean | null
  /** The person changed it. The app saves it, and passes the new value back in `checked`. */
  onChange: (on: boolean) => void
}

function ToggleItem({ checked, onChange, children }: Toggle & { children: string }) {
  return (
    <DropdownMenuCheckboxItem
      checked={checked ?? false}
      disabled={checked === null}
      onCheckedChange={onChange}
    >
      {children}
    </DropdownMenuCheckboxItem>
  )
}

/** "Start at login": whether the app starts when the person signs in. */
export const StartAtLoginItem = (props: Toggle) => (
  <ToggleItem {...props}>Start at login</ToggleItem>
)

/** "Update automatically": whether the app looks for updates and downloads them by itself. */
export const AutoUpdateItem = (props: Toggle) => (
  <ToggleItem {...props}>Update automatically</ToggleItem>
)

const CHECK_LABEL = {
  idle: 'Check for updates',
  checking: 'Checking…',
  current: 'Up to date',
  ready: 'Update ready',
}

/**
 * "Check for updates": looks now, and says what it found in its own label. The menu stays open
 * for that, and the item is as new the next time the menu opens.
 */
export function CheckForUpdatesItem({
  onCheck,
}: {
  /**
   * Looks for an update. True if one is ready, false if the app is up to date, and undefined if
   * looking failed. The app shows why, and doesn't reject.
   */
  onCheck: () => Promise<boolean | undefined>
}) {
  const [state, setState] = useState<keyof typeof CHECK_LABEL>('idle')

  const check = async () => {
    setState('checking')
    let next: keyof typeof CHECK_LABEL = 'idle'
    try {
      const found = await onCheck()
      if (found !== undefined) next = found ? 'ready' : 'current'
    } finally {
      setState(next)
    }
  }

  return (
    <DropdownMenuItem closeOnClick={false} disabled={state !== 'idle'} onClick={() => void check()}>
      {CHECK_LABEL[state]}
    </DropdownMenuItem>
  )
}
