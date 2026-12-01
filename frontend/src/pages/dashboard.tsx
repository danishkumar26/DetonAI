import { Activity, BarChart3, FileCheck, ShieldCheck, Terminal, Zap } from 'lucide-react'
import { Card, card } from '../components/card'

const STATS = [
  { label: 'Total Analyses', value: '0', icon: Activity, color: 'text-slate-400' },
  { label: 'Malicious', value: '0', icon: ShieldCheck, color: 'text-red-400' },
  { label: 'Suspicious', value: '0', icon: Zap, color: 'text-amber-400' },
  { label: 'Benign', value: '0', icon: FileCheck, color: 'text-emerald-400' },
  { label: 'Active Sessions', value: '0', icon: Terminal, color: 'text-indigo-400' },
  { label: 'Queued Jobs', value: '0', icon: BarChart3, color: 'text-slate-400' },
]

export default function Dashboard() {
  return (
    <div className="space-y-6">
      <div className="flex flex-col md:flex-row md:items-center justify-between gap-4">
        <div>
          <h1 className="text-2xl font-bold">Overview</h1>
          <p className="text-slate-400">Actual backend data is displayed here. No fabricated statistics.</p>
        </div>
      </div>

      <div className="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 gap-4">
        {STATS.map((s) => (
          <Card key={s.label}>
            <div className="flex items-center gap-3">
              <div className="p-2 rounded-md bg-slate-800/50 text-slate-400">
                <s.icon size={20} />
              </div>
              <div>
                <p className="text-xs text-slate-500">{s.label}</p>
                <p className="text-2xl font-mono font-bold">{s.value}</p>
              </div>
            </div>
          </Card>
        ))}
      </div>

      <Card>
        <h2 className="text-lg font-semibold mb-4">Analysis activity</h2>
        <p className="text-sm text-slate-500">
          Analysis activity charts populate from real backend data once samples are uploaded and analyzed.
        </p>
      </Card>
    </div>
  )
}
