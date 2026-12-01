import { Card, card } from '../components/card'

export function Card({ children }: { children: React.ReactNode }) {
  return <div className="rounded-xl border border-slate-800 bg-slate-900 p-6">{children}</div>
}

export const card = Card
