import { type ColorScheme, setColorScheme, useColorScheme } from '../lib/color-scheme'
import {
  DropdownMenuRadioGroup,
  DropdownMenuRadioItem,
  DropdownMenuSub,
  DropdownMenuSubContent,
  DropdownMenuSubTrigger,
} from '../ui/dropdown-menu'

const choices: { value: ColorScheme; label: string }[] = [
  { value: 'system', label: 'System' },
  { value: 'light', label: 'Light' },
  { value: 'dark', label: 'Dark' },
]

/**
 * "Theme", for an app's settings menu: light or dark as the system has it, or always one of
 * them. It goes inside a `DropdownMenuContent`, and needs `startColorScheme` to have run.
 */
export function ColorSchemeMenu() {
  const scheme = useColorScheme()
  return (
    <DropdownMenuSub>
      <DropdownMenuSubTrigger>Theme</DropdownMenuSubTrigger>
      <DropdownMenuSubContent className="w-36">
        <DropdownMenuRadioGroup
          value={scheme}
          onValueChange={(value: ColorScheme) => setColorScheme(value)}
        >
          {choices.map(({ value, label }) => (
            <DropdownMenuRadioItem key={value} value={value}>
              {label}
            </DropdownMenuRadioItem>
          ))}
        </DropdownMenuRadioGroup>
      </DropdownMenuSubContent>
    </DropdownMenuSub>
  )
}
