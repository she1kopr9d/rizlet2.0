import { ToastProvider } from '../components/ui'
import { ShowcaseApp } from '../showcase/ShowcaseApp'

export default function ShowcasePage() {
  return (
    <ToastProvider>
      <ShowcaseApp />
    </ToastProvider>
  )
}