# AI Engine

## Multi-agent system

Eight specialized agents, each with defined responsibilities, input/output schemas, model configuration, token limits, timeout controls, evidence references, structured responses, logging, and error handling:

| Agent | Responsibility |
|-------|---------------|
| Static Analysis Agent | File metadata, hashes, PE/ELF, strings, imports, entropy, signatures, YARA |
| Process Analysis Agent | Process trees, execution chains, command lines, suspicious behavior |
| Network Analysis Agent | DNS, IP connections, HTTP/TLS metadata, C2 candidates |
| Behavioral Analysis Agent | Correlates process, filesystem, registry, network events; attack chains |
| Threat Intelligence Agent | VirusTotal, MISP, hash/domain/IP/URL enrichment (optional) |
| Reverse Engineering Agent | Decompiled code, API usage, embedded configs, obfuscation |
| Report Generation Agent | Executive summary, timeline, IOCs, ATT&CK mapping, risk assessment |
| Investigation Reviewer Agent | Detects unsupported claims, verifies evidence, challenges confidence |

## Evidence-first principle

Every AI finding references actual collected evidence:

```json
{
  "finding_id": "finding-001",
  "title": "Suspicious persistence attempt",
  "category": "persistence",
  "confidence": 0.94,
  "evidence_ids": ["event-102", "event-108"],
  "agent": "behavior_analyst",
  "status": "observed"
}
```

AI-generated claims without valid evidence are labeled as hypotheses or rejected.

## Autonomous investigation

Controlled, policy-gated loop: detect event → normalize → AI proposes lead → policy engine validates → approved service collects evidence → AI updates conclusions → reviewer evaluates → report generated. AI may request read-only investigation operations only; it never controls infrastructure.

## Investigation replay

Full history stored: original evidence, agent inputs/outputs, model/provider identifiers, versions, prompts, decisions, tool requests, authorization decisions, findings, report versions. Replay interface lets users inspect each agent's work and compare model conclusions. API keys are never stored in history.
