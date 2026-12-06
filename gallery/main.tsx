import { StrictMode } from 'react'
import { createRoot } from 'react-dom/client'

import { Gallery } from './Gallery'

import './styles.css'

createRoot(document.getElementById('app')!).render(
  <StrictMode>
    <Gallery />
  </StrictMode>,
)
