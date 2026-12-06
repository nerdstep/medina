import { useState } from 'react'

import { ColorSchemeMenu } from '../../shell/color-scheme-menu'
import { Button } from '../../ui/button'
import {
  DropdownMenu,
  DropdownMenuCheckboxItem,
  DropdownMenuContent,
  DropdownMenuGroup,
  DropdownMenuItem,
  DropdownMenuLabel,
  DropdownMenuRadioGroup,
  DropdownMenuRadioItem,
  DropdownMenuSeparator,
  DropdownMenuShortcut,
  DropdownMenuSub,
  DropdownMenuSubContent,
  DropdownMenuSubTrigger,
  DropdownMenuTrigger,
} from '../../ui/dropdown-menu'
import { Row } from '../parts'

export function DropdownMenuSection() {
  const [startsAtLogin, setStartsAtLogin] = useState(true)
  const [corner, setCorner] = useState('off')

  return (
    <div>
      <p className="pb-2 text-sm text-muted-foreground">
        Open each menu, then point at an item or move with the arrow keys.
      </p>
      <Row label="Every part">
        <DropdownMenu>
          <DropdownMenuTrigger render={<Button variant="outline" />}>Open</DropdownMenuTrigger>
          <DropdownMenuContent align="start" className="w-56">
            <DropdownMenuGroup>
              <DropdownMenuLabel>A label</DropdownMenuLabel>
              <DropdownMenuItem>
                An item
                <DropdownMenuShortcut>Ctrl+K</DropdownMenuShortcut>
              </DropdownMenuItem>
              <DropdownMenuItem disabled>A disabled item</DropdownMenuItem>
              <DropdownMenuItem inset>An inset item</DropdownMenuItem>
            </DropdownMenuGroup>
            <DropdownMenuSeparator />
            <DropdownMenuCheckboxItem checked={startsAtLogin} onCheckedChange={setStartsAtLogin}>
              A checkbox item
            </DropdownMenuCheckboxItem>
            <DropdownMenuSub>
              <DropdownMenuSubTrigger>A submenu</DropdownMenuSubTrigger>
              <DropdownMenuSubContent className="w-40">
                <DropdownMenuRadioGroup value={corner} onValueChange={setCorner}>
                  <DropdownMenuRadioItem value="off">Off</DropdownMenuRadioItem>
                  <DropdownMenuRadioItem value="left">Top left</DropdownMenuRadioItem>
                  <DropdownMenuRadioItem value="right">Top right</DropdownMenuRadioItem>
                </DropdownMenuRadioGroup>
              </DropdownMenuSubContent>
            </DropdownMenuSub>
            <DropdownMenuSeparator />
            <DropdownMenuItem variant="destructive">A destructive item</DropdownMenuItem>
          </DropdownMenuContent>
        </DropdownMenu>
      </Row>
      <Row label="Theme">
        <DropdownMenu>
          <DropdownMenuTrigger render={<Button variant="outline" />}>Settings</DropdownMenuTrigger>
          <DropdownMenuContent align="start" className="w-52">
            <DropdownMenuCheckboxItem checked={startsAtLogin} onCheckedChange={setStartsAtLogin}>
              Start at login
            </DropdownMenuCheckboxItem>
            <ColorSchemeMenu />
          </DropdownMenuContent>
        </DropdownMenu>
        <span className="text-sm text-muted-foreground">
          `ColorSchemeMenu`, as it sits in an app’s settings menu
        </span>
      </Row>
    </div>
  )
}
