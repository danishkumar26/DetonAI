import { Settings as SettingsIcon, ShieldAlert, Key, Layout } from 'lucide-react'

export default function Settings() {
  return (
    <div className="max-w-2xl mx-auto space-y-6">
      <h1 className="text-2xl font-bold">Settings</h1>
      <p className="text-slate-400">Application configuration and security policy.</p>

      <div className="card space-y-4">
        <div className="p-6 border-b border-slate-800">
          <h2 className="text-lg font-semibold flex items-center gap-2">
            <Layout size={20} /> Operating mode
          </h2>
          <p className="text-sm text-slate-500 mt-1">
            Offline mode is <span className="text-emerald-400 font-medium">enabled</span>. No external AI calls or threat intelligence lookups are made.
          </p>
        </div>
        <div className="p-6 border-b border-slate-800">
          <h2 className="text-lg font-semibold flex items-center gap-2">
            <ShieldAlert size={20} /> Security
          </h2>
          <ul className="text-sm text-slate-400 mt-2 space-y-1 list-disc list-inside">
            <li>TLS required</li>
            <li>Guest network disabled by default</li>
            <li>VM resource limits enforced</li>
            <li>Secrets masked in logs</li>
          </ul>
        </div>
        <div className="p-6">
          <h2 className="text-lg font-semibold flex items-center gap-2">
            <Key size={20} /> API keys
          </h2>
          <p className="text-sm text-slate-500 mt-1">API keys are never stored in plaintext and never exposed to the frontend. Configure them in config/config.toml.</p>
        </div>
      </div>
    </div>
  )
}
