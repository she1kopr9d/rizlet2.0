import { ToastProvider } from './components/ui'
import { ShowcaseApp } from './showcase/ShowcaseApp'

export default function App() {
  return (
    <ToastProvider>
      <ShowcaseApp />
    </ToastProvider>
  )
}
