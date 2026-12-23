import { StrictMode } from 'react'
import { createRoot } from 'react-dom/client'
import '../styles.css'
import './poe2.css'
import init, { Poe2Bridge } from '../wasm/pkg/solver.js'
import { App } from './App'

const element = document.getElementById('root')
if (!element) throw new Error('the page has no #root')
const root = createRoot(element)

void (async () => {
  try {
    await init()
    const bridge = new Poe2Bridge()
    root.render(
      <StrictMode>
        <App bridge={bridge} />
      </StrictMode>,
    )
  } catch (reason) {
    const text = reason instanceof Error ? reason.message : String(reason)
    root.render(<div className="banner banner-error">The calculator could not start: {text}</div>)
  }
})()
