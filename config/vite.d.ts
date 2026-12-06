// Written by hand to match vite.js.
import type { UserConfig } from 'vite'

export interface MedinaOptions {
  /** The dev server's port. Each app has its own, so they can run side by side. */
  port: number
  /** The browsers to build JavaScript and CSS for. Chrome 123 and Safari 18.3 unless set. */
  targets?: string[]
}

/** The Vite config that the apps share. */
export default function medina(options: MedinaOptions): UserConfig
