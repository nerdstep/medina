import { StrictMode } from 'react'
import { createRoot } from 'react-dom/client'

import { startColorScheme } from '../lib/color-scheme'
import { Gallery } from './Gallery'

import './styles.css'

// Before the first render, as an app does it.
startColorScheme()

createRoot(document.getElementById('app')!).render(
  <StrictMode>
    <Gallery />
  </StrictMode>,
)
