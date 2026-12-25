import { StrictMode } from 'react'
import { createRoot } from 'react-dom/client'
import '../styles.css'
import './poe2.css'
import init, { Poe2Bridge } from '../wasm/pkg/solver.js'
import { App } from './App'

/** Local storage, or `null` when the browser refuses it. */
function storage(): Storage | null {
  try {
    return window.localStorage
  } catch {
    return null
  }
}

const element = document.getElementById('root')
if (!element) throw new Error('the page has no #root')
const root = createRoot(element)

void (async () => {
  try {
    await init()
    const bridge = new Poe2Bridge()
    root.render(
      <StrictMode>
        <App bridge={bridge} storage={storage()} />
      </StrictMode>,
    )
  } catch (reason) {
    const text = reason instanceof Error ? reason.message : String(reason)
    root.render(<div className="banner banner-error">The calculator could not start: {text}</div>)
  }
})()
