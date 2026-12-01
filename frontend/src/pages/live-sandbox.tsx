import { Monitor, Play, StopCircle } from 'lucide-react'

export default function LiveSandbox() {
  return (
    <div className="max-w-4xl mx-auto space-y-6">
      <h1 className="text-2xl font-bold">Live Sandbox</h1>
      <p className="text-slate-400">Browser-based interactive access to a guest desktop via an authenticated streaming gateway.</p>

      <div className="card aspect-video relative overflow-hidden bg-black">
        <div className="absolute inset-0 flex items-center justify-center text-slate-600">
          <Monitor size={48} className="mb-2" />
          <p className="text-sm">No active session. Start a dynamic analysis to open a live desktop.</p>
        </div>
        <div className="absolute top-4 right-4 flex gap-2">
          <button className="btn-primary disabled:opacity-50 disabled:pointer-events-none" disabled>
            <Play size={16} /> Connect
          </button>
          <button className="btn-danger disabled:opacity-50 disabled:pointer-events-none" disabled>
            <StopCircle size={16} /> Disconnect
          </button>
        </div>
      </div>

      <div className="grid grid-cols-1 md:grid-cols-4 gap-4">
        <div className="card p-4">
          <p className="text-xs text-slate-500 uppercase tracking-wider">VM status</p>
          <p className="text-lg font-mono">Stopped</p>
        </div>
        <div className="card p-4">
          <p className="text-xs text-slate-500 uppercase tracking-wider">Analysis timer</p>
          <p className="text-lg font-mono">00:00</p>
        </div>
        <div className="card p-4">
          <p className="text-xs text-slate-500 uppercase tracking-wider">Connection</p>
          <p className="text-lg font-mono text-red-400">Disconnected</p>
        </div>
        <div className="card p-4">
          <p className="text-xs text-slate-500 uppercase tracking-wider">Network</p>
          <p className="text-lg font-mono">Offline</p>
        </div>
      </div>
    </div>
  )
}
