# DetonAI

**DetonAI — Open-source, AI-powered, model-agnostic malware analysis and sandbox platform built with Rust.**

Detonate. Investigate. Understand.

DetonAI is a professional, extensible, secure, open-source AI-powered malware analysis platform. It combines interactive malware execution, behavioral monitoring, static and dynamic analysis, threat intelligence enrichment, evidence-first AI investigation, and enterprise SOC-style dashboards — without being a basic file scanner, frontend-only dashboard, or LLM wrapper.

## Capabilities

- Upload suspicious files and calculate SHA256/SHA512 hashes
- Static analysis: PE/ELF parsing, strings, entropy, YARA, digital signatures
- Dynamic analysis in disposable QEMU/KVM VMs on dedicated sandbox workers
- Browser-based interactive sandbox (noVNC/WebRTC) through an authenticated streaming gateway
- Multi-agent AI investigation: static, process, network, behavior, threat intelligence, reverse engineering, reporting, reviewer agents
- Model-agnostic LLM routing: OpenAI, Anthropic, Ollama, vLLM, LM Studio, and any OpenAI-compatible endpoint
- Evidence-first conclusions — every AI finding references actual collected evidence
- Investigation replay with full history
- IOC extraction and MITRE ATT&CK mapping
- JSON/HTML/PDF report generation
- Distributed worker management with mTLS authentication
- Plugin architecture for custom analyzers, file parsers, agents, and threat intel connectors
- Genuine offline mode — no external AI calls or threat intel lookups

## Security

Malware execution never occurs on the API server or in the user's browser. Dedicated sandbox workers are isolated from application services. The AI system never controls security boundaries directly. All guest-to-host communication is explicitly restricted.

**Security is the foundation. Evidence is the truth. AI is the analyst.**

See [`docs/security.md`](docs/security.md) and [`docs/threat-model.md`](docs/threat-model.md) for the documented threat model and security boundaries.

## Repository structure

Per spec Section 25:

```
DetonAI/
├── backend/           # Rust Axum API gateway
├── crates/            # Shared Rust library crates
├── agents/            # Multi-agent AI analysis agents
├── plugins/           # Plugin extensions
├── monitoring/        # Guest OS monitoring agents (Windows/Linux)
├── frontend/          # React + TypeScript web app
├── config/            # Configuration files
├── migrations/        # PostgreSQL migrations
├── deployment/        # Local / control-plane / worker deployment
├── docs/              # Architecture, security, installation docs
├── tests/             # Integration and security tests
└── .github/           # CI/CD workflows
```

## Getting started

See [`docs/installation.md`](docs/installation.md) for local self-hosted installation and [`docs/configuration.md`](docs/configuration.md) for LLM provider setup.

## Milestones

Development follows the milestone plan in `DetonAI.md` (Section 26). Milestone 1 (Foundation) is the current focus.

## License

Apache-2.0. See [`LICENSE`](LICENSE).

## Security policy

See [`SECURITY.md`](SECURITY.md) for vulnerability disclosure.
