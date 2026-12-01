import { TableContainer } from '../components/table'

const HEADERS = ['Sample', 'SHA256', 'Verdict', 'Status', 'Submitted']
const ROWS = [
  { sample: 'invoice_2026.pdf.exe', sha256: 'a3f5...', verdict: 'Malicious', status: 'Completed', submitted: '2m ago' },
  { sample: 'setup_workflow.msi', sha256: 'b7c1...', verdict: 'Suspicious', status: 'Completed', submitted: '1h ago' },
  { sample: 'document.docm', sha256: 'd4e2...', verdict: 'Unknown', status: 'Running', submitted: '3h ago' },
]

export default function AnalysisHistory() {
  return (
    <div className="max-w-full">
      <h1 className="text-2xl font-bold">Analysis History</h1>
      <TableContainer headers={HEADERS} rows={ROWS.map(r => [
        <span key="s" className="truncate">{r.sample}</span>,
        <span key="h" className="text-slate-400 text-xs font-mono">{r.sha256}</span>,
        <span key="v" className={`badge badge-${r.verdict.toLowerCase()}`}>{r.verdict}</span>,
        <span key="st" className="text-slate-400 text-xs">{r.status}</span>,
        <span key="t" className="text-slate-500 text-xs">{r.submitted}</span>,
      ])} />
    </div>
  )
}
