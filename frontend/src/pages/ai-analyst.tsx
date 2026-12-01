import { Bot, MessageCircle, Clock, FileText } from 'lucide-react'

const EXAMPLES = [
  'What did this sample do?',
  'Why is this process suspicious?',
  'Which files were modified?',
  'Did it attempt persistence?',
  'Which domains were contacted?',
  'What evidence supports the verdict?',
  'Which ATT&CK techniques were observed?',
]

export default function AIAnalyst() {
  return (
    <div className="max-w-3xl mx-auto space-y-6">
      <div className="flex flex-col md:flex-row md:items-center justify-between gap-4">
        <div>
          <h1 className="text-2xl font-bold">AI Analyst</h1>
          <p className="text-slate-400">Conversational investigation. Responses link to actual evidence.</p>
        </div>
        <div className="flex items-center gap-2 text-xs text-slate-500">
          <div className="flex items-center gap-1">
            <div className="w-2 h-2 rounded-full bg-emerald-500" />
            <span>local · ollama</span>
          </div>
        </div>
      </div>

      <div className="card h-[600px] flex flex-col overflow-hidden">
        <div className="flex-1 overflow-y-auto p-4 space-y-4">
          <div className="flex gap-3">
            <div className="p-2 rounded-md bg-slate-800 text-slate-400">
              <Bot size={20} />
            </div>
            <div className="text-sm text-slate-300">
              Hello. I'm your AI malware analyst. Ask me about any analysis — I'll ground every answer in collected evidence.
            </div>
          </div>
        </div>
        <div className="border-t border-slate-800 p-4">
          <div className="flex gap-2">
            <input
              type="text"
              placeholder="Ask about an analysis..."
              className="input flex-1"
            />
            <button className="btn-primary">Send</button>
          </div>
          <div className="mt-3 flex gap-2">
            {EXAMPLES.map((q, i) => (
              <button
                key={i}
                className="text-xs px-3 py-1.5 rounded-md border border-slate-700 bg-slate-800/50 text-slate-400 hover:text-slate-100 hover:border-slate-500 transition-colors"
              >
                {q}
              </button>
            ))}
          </div>
        </div>
      </div>
    </div>
  )
}
