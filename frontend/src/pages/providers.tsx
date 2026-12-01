import { ShieldAlert, Plus, Database, RefreshCw } from 'lucide-react'

const PROVIDERS = [
  { name: 'local', type: 'OpenAI-compatible', url: 'http://localhost:11434/v1', model: 'your-model', enabled: true, streaming: true, tools: false },
  { name: 'cloud', type: 'OpenAI-compatible', url: 'https://your-provider.example/v1', model: 'your-model', enabled: false, streaming: true, tools: true },
]

export default function Providers() {
  return (
    <div className="max-w-4xl mx-auto space-y-6">
      <div className="flex flex-col md:flex-row md:items-center justify-between gap-4">
        <div>
          <h1 className="text-2xl font-bold">AI Providers</h1>
          <p className="text-slate-400">Configure model-agnostic LLM endpoints. Secrets are never exposed to the frontend.</p>
        </div>
        <button className="btn-primary flex items-center gap-2">
          <Plus size={16} /> Add provider
        </button>
      </div>

      <div className="card overflow-hidden">
        <table className="w-full text-left">
          <thead>
            <tr className="border-b border-slate-800 text-xs uppercase text-slate-500">
              <th className="pb-3 font-medium">Name</th>
              <th className="pb-3 font-medium">Type</th>
              <th className="pb-3 font-medium">Invoke URL</th>
              <th className="pb-3 font-medium">Model</th>
              <th className="pb-3 font-medium">Enabled</th>
              <th className="pb-3 font-medium">Streaming</th>
              <th className="pb-3 font-medium">Tools</th>
              <th className="pb-3 font-medium">Actions</th>
            </tr>
          </thead>
          <tbody className="divide-y divide-slate-800">
            {PROVIDERS.map((p) => (
              <tr key={p.name} className="text-sm">
                <td className="py-4 font-mono">{p.name}</td>
                <td className="py-4 text-slate-400">{p.type}</td>
                <td className="py-4 text-slate-400 text-xs truncate max-w-xs">{p.url}</td>
                <td className="py-4 text-slate-400">{p.model}</td>
                <td className="py-4">
                  <span className={`inline-flex items-center rounded-full px-2 py-0.5 text-xs ${p.enabled ? 'bg-emerald-900/20 text-emerald-400 border border-emerald-900/30' : 'bg-slate-800/50 text-slate-500 border border-slate-700/50'}`}>
                    {p.enabled ? 'Enabled' : 'Disabled'}
                  </span>
                </td>
                <td className="py-4">{p.streaming ? 'Yes' : 'No'}</td>
                <td className="py-4">{p.tools ? 'Yes' : 'No'}</td>
                <td className="py-4 flex gap-2">
                  <button className="text-xs px-3 py-1.5 rounded-md border border-slate-700 bg-slate-800/50 text-slate-300 hover:text-slate-100">Test</button>
                  <button className="text-xs px-3 py-1.5 rounded-md border border-slate-700 bg-slate-800/50 text-slate-300 hover:text-slate-100">Edit</button>
                  {p.enabled && (
                    <button className="text-xs px-3 py-1.5 rounded-md border border-red-900/50 bg-red-900/10 text-red-400 hover:bg-red-900/30">Remove</button>
                  )}
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>

      <div className="grid grid-cols-1 md:grid-cols-3 gap-6">
        {[Database, RefreshCw, ShieldAlert].map((Icon, i) => (
          <Card key={i}>
            <div className="p-3 rounded-md bg-slate-800/50 text-slate-400 mb-3"><Icon size={20} /></div>
            <p className="text-sm text-slate-300">{i === 0 ? 'Secret storage' : i === 1 ? 'Connection tests' : 'Prompt-injection guards'}</p>
          </Card>
        ))}
      </div>
    </div>
  )
}

function Card({ children }: { children: React.ReactNode }) {
  return <div className="rounded-xl border border-slate-800 bg-slate-900 p-6">{children}</div>
}
