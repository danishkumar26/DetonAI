import { BrowserRouter, Routes, Route } from 'react-router-dom'
import Dashboard from './pages/dashboard'
import NewAnalysis from './pages/new-analysis'
import AnalysisHistory from './pages/analysis-history'
import AnalysisWorkspace from './pages/analysis-workspace'
import LiveSandbox from './pages/live-sandbox'
import AIAnalyst from './pages/ai-analyst'
import Providers from './pages/providers'
import Workers from './pages/workers'
import Settings from './pages/settings'
import NotFound from './pages/not-found'
import { Navbar } from './components/navbar'

export default function App() {
  return (
    <BrowserRouter>
      <div className="min-h-screen bg-slate-950 text-slate-100">
        <Navbar />
        <main className="container mx-auto px-4 py-6">
          <Routes>
            <Route path="/" element={<Dashboard />} />
            <Route path="/new-analysis" element={<NewAnalysis />} />
            <Route path="/analyses" element={<AnalysisHistory />} />
            <Route path="/analysis/:id" element={<AnalysisWorkspace />} />
            <Route path="/sandbox/:id" element={<LiveSandbox />} />
            <Route path="/ai-analyst" element={<AIAnalyst />} />
            <Route path="/providers" element={<Providers />} />
            <Route path="/workers" element={<Workers />} />
            <Route path="/settings" element={<Settings />} />
            <Route path="*" element={<NotFound />} />
          </Routes>
        </main>
      </div>
    </BrowserRouter>
  )
}
