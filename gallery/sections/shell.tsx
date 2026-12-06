import { useState } from 'react'

import { ColorSchemeMenu } from '../../shell/color-scheme-menu'
import { AutoUpdateItem, CheckForUpdatesItem, StartAtLoginItem } from '../../shell/settings-items'
import { UpdateBar } from '../../shell/update-bar'
import { Button } from '../../ui/button'
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuSeparator,
  DropdownMenuTrigger,
} from '../../ui/dropdown-menu'
import { Row } from '../parts'

const later = (ms: number) => new Promise((done) => setTimeout(done, ms))

/** What sits around updates and settings, with made-up answers in place of an app's. */
export function ShellSection() {
  const [startsAtLogin, setStartsAtLogin] = useState<boolean | null>(true)
  const [autoUpdates, setAutoUpdates] = useState<boolean | null>(true)
  const [finds, setFinds] = useState(true)
  const [opened, setOpened] = useState(0)

  return (
    <div>
      <p className="pb-2 text-sm text-muted-foreground">
        The update bar goes across the top of an app’s window. Here, “Restart to update” fails after
        two seconds, as that’s the only time an app is still there to show it.
      </p>
      <Row label="Update bar">
        <div className="w-full overflow-hidden rounded-lg border bg-background">
          <UpdateBar
            name="ROCI"
            version="1.4.0"
            onInstall={() => later(2000)}
            onWhatsNew={() => setOpened((n) => n + 1)}
          />
          <p className="p-4 text-sm text-muted-foreground">
            The app’s window. “What’s new” was opened {opened} {opened === 1 ? 'time' : 'times'}.
          </p>
        </div>
      </Row>
      <Row label="Settings items">
        <DropdownMenu>
          <DropdownMenuTrigger render={<Button variant="outline" />}>Settings</DropdownMenuTrigger>
          <DropdownMenuContent align="start" className="w-52">
            <StartAtLoginItem checked={startsAtLogin} onChange={setStartsAtLogin} />
            <ColorSchemeMenu />
            <DropdownMenuSeparator />
            <AutoUpdateItem checked={autoUpdates} onChange={setAutoUpdates} />
            <CheckForUpdatesItem
              onCheck={async () => {
                await later(1500)
                return finds
              }}
            />
            <DropdownMenuSeparator />
            <DropdownMenuItem>Quit</DropdownMenuItem>
          </DropdownMenuContent>
        </DropdownMenu>
        <Button variant="ghost" size="sm" aria-pressed={finds} onClick={() => setFinds(!finds)}>
          A check finds {finds ? 'an update' : 'nothing'}
        </Button>
        <Button
          variant="ghost"
          size="sm"
          onClick={() => {
            setStartsAtLogin(startsAtLogin === null ? true : null)
            setAutoUpdates(autoUpdates === null ? true : null)
          }}
        >
          The app {startsAtLogin === null ? 'doesn’t know yet' : 'knows its settings'}
        </Button>
      </Row>
    </div>
  )
}
