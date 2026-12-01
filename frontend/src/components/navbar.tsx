import { Link, useLocation } from 'react-router-dom'
import { LayoutDashboard, Upload, History, Monitor, Bot, Settings as SettingsIcon, ShieldAlert } from 'lucide-react'

const NAV = [
  { path: '/', label: 'Overview', icon: LayoutDashboard },
  { path: '/new-analysis', label: 'New Analysis', icon: Upload },
  { path: '/analyses', label: 'Analysis History', icon: History },
  { path: '/sandbox', label: 'Live Sandbox', icon: Monitor },
  { path: '/ai-analyst', label: 'AI Analyst', icon: Bot },
  { path: '/providers', label: 'AI Providers', icon: ShieldAlert },
  { path: '/workers', label: 'Workers', icon: Monitor },
  { path: '/settings', label: 'Settings', icon: SettingsIcon },
]

export function Navbar() {
  const location = useLocation()
  return (
    <nav className="sticky top-0 z-20 border-b border-slate-800 bg-slate-900/80 backdrop-blur">
      <div className="container mx-auto px-4 h-12 flex items-center justify-between">
        <Link to="/" className="flex items-center gap-2 font-bold text-xl tracking-tight">
          <span className="text-indigo-500">▲</span> DetonAI
        </Link>
        <div className="flex items-center gap-2">
          {NAV.map((item) => {
            const Icon = item.icon
            const active = location.pathname === item.path || (item.path !== '/' && location.pathname.startsWith(item.path))
            return (
              <Link
                key={item.path}
                to={item.path}
                className={`flex items-center gap-2 px-3 py-2 text-sm font-medium rounded-md transition-colors ${
                  active
                    ? 'bg-indigo-600/20 text-indigo-400 border border-indigo-500/30'
                    : 'text-slate-400 hover:text-slate-100 hover:bg-slate-800'
                }`}
              >
                <Icon size={18} />
                {item.label}
              </Link>
            )
          })}
        </div>
      </div>
    </nav>
  )
}
