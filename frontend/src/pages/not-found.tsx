import { AlertTriangle } from 'lucide-react'

export default function NotFound() {
  return (
    <div className="min-h-[60vh] flex flex-col items-center justify-center text-center">
      <AlertTriangle size={64} className="text-slate-600 mb-4" />
      <h1 className="text-3xl font-bold">Not found</h1>
      <p className="text-slate-400 mt-2">The page you're looking for doesn't exist.</p>
    </div>
  )
}
