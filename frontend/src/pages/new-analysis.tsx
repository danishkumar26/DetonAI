import { useState } from 'react'
import { Upload, FileText, ShieldAlert, Info } from 'lucide-react'

const NETWORK_MODES = [
  { value: 'offline', label: 'Offline (no network)' },
  { value: 'simulated', label: 'Simulated (mock DNS/HTTP)' },
  { value: 'controlled_research', label: 'Controlled research (admin only)' },
]

const GUEST_OSES = ['Windows 10', 'Windows 11', 'Ubuntu 22.04', 'Debian 12']

export default function NewAnalysis() {
  const [filename, setFilename] = useState('')
  const [guestOs, setGuestOs] = useState(GUEST_OSES[0])
  const [networkMode, setNetworkMode] = useState(NETWORK_MODES[0].value)
  const [timeout, setTimeout] = useState('600')
  const [profile, setProfile] = useState('static_and_dynamic')

  const handleDrop = (e: React.DragEvent<HTMLDivElement>) => {
    e.preventDefault()
    const file = e.dataTransfer.files[0]
    if (file) setFilename(file.name)
  }

  return (
    <div className="max-w-2xl mx-auto space-y-6">
      <h1 className="text-2xl font-bold">New Analysis</h1>

      <div className="space-y-6">
        <div
          onDragOver={(e) => e.preventDefault()}
          onDragLeave={(e) => e.preventDefault()}
          onDrop={handleDrop}
          className="card border-2 border-dashed border-slate-700 rounded-xl p-10 text-center hover:border-indigo-500 transition-colors cursor-pointer group"
        >
          <Upload size={40} className="mx-auto text-slate-500 group-hover:text-indigo-400 transition-colors" />
          <p className="mt-4 text-sm text-slate-400">
            Drag and drop a file here, or <span className="text-indigo-400 font-medium">click to browse</span>
          </p>
          <input
            type="file"
            className="hidden"
            onChange={(e) => {
              const f = e.target.files?.[0]
              if (f) setFilename(f.name)
            }}
          />
          {filename && (
            <p className="mt-2 text-sm text-emerald-400">{filename} selected</p>
          )}
        </div>

        <div className="grid grid-cols-1 md:grid-cols-2 gap-6">
          <div className="space-y-2">
            <label className="text-sm font-medium text-slate-300">Guest OS</label>
            <select
              value={guestOs}
              onChange={(e) => setGuestOs(e.target.value)}
              className="input"
            >
              {GUEST_OSES.map((os) => (
                <option key={os} value={os}>
                  {os}
                </option>
              ))}
            </select>
          </div>
          <div className="space-y-2">
            <label className="text-sm font-medium text-slate-300">Analysis profile</label>
            <select
              value={profile}
              onChange={(e) => setProfile(e.target.value)}
              className="input"
            >
              <option value="static_only">Static only</option>
              <option value="dynamic_only">Dynamic only</option>
              <option value="static_and_dynamic">Static + dynamic</option>
            </select>
          </div>
        </div>

        <div className="grid grid-cols-1 md:grid-cols-3 gap-6">
          <div className="space-y-2">
            <label className="text-sm font-medium text-slate-300">Network mode</label>
            <select
              value={networkMode}
              onChange={(e) => setNetworkMode(e.target.value)}
              className="input"
            >
              {NETWORK_MODES.map((m) => (
                <option key={m.value} value={m.value}>
                  {m.label}
                </option>
              ))}
            </select>
            {networkMode !== 'offline' && (
              <div className="flex items-center gap-2 mt-2 text-xs text-amber-400">
                <ShieldAlert size={14} /> External network access requires administrator authorization
              </div>
            )}
          </div>
          <div className="space-y-2">
            <label className="text-sm font-medium text-slate-300">Timeout (seconds)</label>
            <input
              type="number"
              value={timeout}
              onChange={(e) => setTimeout(e.target.value)}
              className="input"
            />
          </div>
        </div>

        <div className="bg-slate-900/50 border border-slate-800 rounded-lg p-4">
          <div className="flex items-start gap-3">
            <Info size={18} className="text-slate-500 shrink-0" />
            <div>
              <p className="text-sm font-medium text-slate-300">Privacy &amp; safety</p>
              <p className="text-xs text-slate-500 mt-1">
                Malware executes only on dedicated sandbox workers — never on this API server or in your browser.
                Network access is disabled by default. External AI and threat intelligence lookups are off unless
                explicitly enabled in provider settings.
              </p>
            </div>
          </div>
        </div>

        <button className="btn-primary w-full py-3">
          Submit analysis
        </button>
      </div>
    </div>
  )
}
