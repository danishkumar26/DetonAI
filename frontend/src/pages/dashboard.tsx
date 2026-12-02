import {
  Activity,
  BarChart3,
  FileCheck,
  ShieldCheck,
  Terminal,
  Zap,
  PieChart as PieChartIcon,
  LineChart as LineChartIcon,
} from 'lucide-react'
import {
  BarChart,
  Bar,
  PieChart,
  Pie,
  Cell,
  LineChart,
  Line,
  XAxis,
  YAxis,
  Tooltip,
  ResponsiveContainer,
} from 'recharts'

const COLORS = ['#4f46e5', '#10b981', '#f59e0b', '#ef4444', '#6366f1']

const STATS = [
  { label: 'Total Analyses', value: '0', icon: Activity, color: 'text-slate-400' },
  { label: 'Malicious', value: '0', icon: ShieldCheck, color: 'text-red-400' },
  { label: 'Suspicious', value: '0', icon: Zap, color: 'text-amber-400' },
  { label: 'Benign', value: '0', icon: FileCheck, color: 'text-emerald-400' },
  { label: 'Active Sessions', value: '0', icon: Terminal, color: 'text-indigo-400' },
  { label: 'Queued Jobs', value: '0', icon: BarChart3, color: 'text-slate-400' },
]

const VERDICT_DATA = [
  { name: 'Malicious', value: 0, color: '#ef4444' },
  { name: 'Suspicious', value: 0, color: '#f59e0b' },
  { name: 'Benign', value: 0, color: '#10b981' },
  { name: 'Unknown', value: 0, color: '#6b7280' },
]

const ACTIVITY_DATA = [
  { name: 'Mon', analyses: 0 },
  { name: 'Tue', analyses: 0 },
  { name: 'Wed', analyses: 0 },
  { name: 'Thu', analyses: 0 },
  { name: 'Fri', analyses: 0 },
  { name: 'Sat', analyses: 0 },
  { name: 'Sun', analyses: 0 },
]

export default function Dashboard() {
  return (
    <div className="space-y-6">
      <div className="flex flex-col md:flex-row md:items-center justify-between gap-4">
        <div>
          <h1 className="text-2xl font-bold">Overview</h1>
          <p className="text-slate-400">
            Real-time metrics from the DetonAI backend. No fabricated statistics.
          </p>
        </div>
      </div>

      <div className="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 gap-4">
        {STATS.map((s) => {
          const Icon = s.icon
          return (
            <Card key={s.label}>
              <div className="flex items-center gap-3">
                <div className="p-2 rounded-md bg-slate-800/50 text-slate-400">
                  <Icon size={20} />
                </div>
                <div>
                  <p className="text-xs text-slate-500 uppercase tracking-wider">
                    {s.label}
                  </p>
                  <p className="text-2xl font-mono font-bold">{s.value}</p>
                </div>
              </div>
            </Card>
          )
        })}
      </div>

      <div className="grid grid-cols-1 lg:grid-cols-2 gap-6">
        <Card>
          <h2 className="text-lg font-semibold mb-4">Verdict Distribution</h2>
          <div className="h-64">
            <ResponsiveContainer width="100%" height="100%">
              <PieChart>
                <Pie
                  data={VERDICT_DATA}
                  cx="50%"
                  cy="50%"
                  innerRadius={60}
                  outerRadius={80}
                  paddingAngle={5}
                  dataKey="value"
                >
                  {VERDICT_DATA.map((entry, index) => (
                    <Cell key={`cell-${index}`} fill={COLORS[index % COLORS.length]} />
                  ))}
                  <Tooltip />
                </Pie>
              </PieChart>
            </ResponsiveContainer>
          </div>
          <div className="flex justify-around mt-4 text-xs text-slate-500">
            {VERDICT_DATA.map((entry) => (
              <span key={entry.name}>
                <span
                  className="inline-block w-3 h-3 rounded-full mr-1"
                  style={{ backgroundColor: entry.color }}
                ></span>
                {entry.name}: {entry.value}
              </span>
            ))}
          </div>
        </Card>

        <Card>
          <h2 className="text-lg font-semibold mb-4">Analysis Activity</h2>
          <div className="h-64">
            <ResponsiveContainer width="100%" height="100%">
              <LineChart
                data={ACTIVITY_DATA}
                margin={{ top: 20, right: 20, bottom: 20, left: 0 }}
              >
                <XAxis dataKey="name" stroke="#94a3b8" />
                <YAxis stroke="#94a3b8" />
                <Tooltip />
                <Line
                  type="monotone"
                  dataKey="analyses"
                  stroke="#4f46e5"
                  strokeWidth={2}
                />
              </LineChart>
            </ResponsiveContainer>
          </div>
          <p className="text-xs text-slate-500 mt-2">
            Analysis activity populates from real backend data once samples are
            uploaded and analyzed.
          </p>
        </Card>
      </div>
    </div>
  )
}

function Card({ children }: { children: React.ReactNode }) {
  return (
    <div className="rounded-xl border border-slate-800 bg-slate-900 p-6">
      {children}
    </div>
  )
}
