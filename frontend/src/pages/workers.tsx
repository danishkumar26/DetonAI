import { Monitor, Database, Users, AlertCircle } from 'lucide-react'

const WORKERS = [
  { id: 'worker-01', hostname: 'sandbox-worker-01', status: 'healthy', os: 'Linux', kvm: 'Available', jobs: 0 },
  { id: 'worker-02', hostname: 'sandbox-worker-02', status: 'offline', os: 'Linux', kvm: 'Available', jobs: 0 },
]

export default function Workers() {
  return (
    <div className="max-w-4xl mx-auto space-y-6">
      <h1 className="text-2xl font-bold">Workers</h1>
      <p className="text-slate-400">Distributed sandbox worker management with mTLS authentication.</p>

      <div className="card overflow-hidden">
        <table className="w-full text-left">
          <thead>
            <tr className="border-b border-slate-800 text-xs uppercase text-slate-500">
              <th className="pb-3 font-medium">ID</th>
              <th className="pb-3 font-medium">Hostname</th>
              <th className="pb-3 font-medium">Status</th>
              <th className="pb-3 font-medium">OS</th>
              <th className="pb-3 font-medium">KVM</th>
              <th className="pb-3 font-medium">Jobs</th>
              <th className="pb-3 font-medium">Actions</th>
            </tr>
          </thead>
          <tbody className="divide-y divide-slate-800">
            {WORKERS.map((w) => (
              <tr key={w.id} className="text-sm">
                <td className="py-4 font-mono">{w.id}</td>
                <td className="py-4 text-slate-300">{w.hostname}</td>
                <td className="py-4">
                  <span className={`inline-flex items-center rounded-full px-2 py-0.5 text-xs ${w.status === 'healthy' ? 'bg-emerald-900/20 text-emerald-400 border border-emerald-900/30' : 'bg-red-900/20 text-red-400 border border-red-900/30'}`}>
                    {w.status}
                  </span>
                </td>
                <td className="py-4 text-slate-400">{w.os}</td>
                <td className="py-4 text-slate-400">{w.kvm}</td>
                <td className="py-4 text-slate-400">{w.jobs}</td>
                <td className="py-4">
                  {w.status === 'healthy' ? (
                    <button className="text-xs px-3 py-1.5 rounded-md border border-red-900/50 bg-red-900/10 text-red-400 hover:bg-red-900/30">Revoke</button>
                  ) : (
                    <button className="text-xs px-3 py-1.5 rounded-md border border-slate-700 bg-slate-800/50 text-slate-300 disabled:opacity-50 disabled:pointer-events-none">Register</button>
                  )}
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>

      <div className="grid grid-cols-1 md:grid-cols-4 gap-6">
        <StatCard icon={<Monitor size={20} />} label="Total workers" value={WORKERS.length} />
        <StatCard icon={<Database size={20} />} label="Registered" value={WORKERS.filter(w => w.status === 'healthy').length} />
        <StatCard icon={<AlertCircle size={20} />} label="Offline" value={WORKERS.filter(w => w.status !== 'healthy').length} />
        <StatCard icon={<Users size={20} />} label="Active jobs" value={0} />
      </div>
    </div>
  )
}

function StatCard({ icon, label, value }: { icon: React.ReactNode; label: string; value: number | string }) {
  return (
    <div className="card">
      <div className="p-3 rounded-md bg-slate-800/50 text-slate-400 mb-3">{icon}</div>
      <p className="text-xs text-slate-500 uppercase tracking-wider">{label}</p>
      <p className="text-2xl font-mono font-bold">{value}</p>
    </div>
  )
}
