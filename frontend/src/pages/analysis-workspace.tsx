import { useParams } from 'react-router-dom'
import { LayoutDashboard, Activity, Network, Layers, File, Clock, Monitor, Bot, ShieldAlert } from 'lucide-react'

const TABS = [
  { key: 'overview', label: 'Overview', icon: Activity },
  { key: 'live', label: 'Live Desktop', icon: Monitor },
  { key: 'process', label: 'Process Tree', icon: Tree },
  { key: 'behavior', label: 'Behavior Timeline', icon: Clock },
  { key: 'filesystem', label: 'Filesystem', icon: File },
  { key: 'registry', label: 'Registry', icon: Layers },
  { key: 'network', label: 'Network', icon: Network },
  { key: 'memory', label: 'Memory', icon: Layers },
  { key: 'iocs', label: 'IOCs', icon: ShieldAlert },
  { key: 'attck', label: 'MITRE ATT&CK', icon: Layers },
  { key: 'ai', label: 'AI Investigation', icon: Bot },
  { key: 'replay', label: 'Investigation Replay', icon: Clock },
  { key: 'events', label: 'Raw Events', icon: File },
  { key: 'report', label: 'Report', icon: File },
]

export default function AnalysisWorkspace() {
  const { id } = useParams<{ id: string }>()
  const [activeTab, setActiveTab] = useState('overview')

  return (
    <div className="space-y-6">
      <div className="flex flex-col md:flex-row md:items-center justify-between gap-4">
        <div>
          <h1 className="text-2xl font-bold">Analysis {id}</h1>
          <p className="text-slate-400">Evidence-backed investigation workspace.</p>
        </div>
        <div className="flex gap-2">
          <button className="btn-primary">Export report</button>
          <button className="btn-danger">Cancel analysis</button>
        </div>
      </div>

      <div className="flex gap-2 overflow-x-auto pb-2">
        {TABS.map((tab) => (
          <button
            key={tab.key}
            onClick={() => setActiveTab(tab.key)}
            className={`px-4 py-2 text-sm rounded-md border transition-colors ${
              activeTab === tab.key
                ? 'bg-indigo-600/20 text-indigo-400 border-indigo-500/30'
                : 'border-slate-700 text-slate-400 hover:text-slate-100 hover:bg-slate-800'
            }`}
          >
            <tab.icon size={16} /> {tab.label}
          </button>
        ))}
      </div>

      <div className="card">
        <p className="text-sm text-slate-500">
          Tab "{activeTab}" content. Real analysis data populates here from the backend once an analysis exists.
        </p>
      </div>
    </div>
  )
}
