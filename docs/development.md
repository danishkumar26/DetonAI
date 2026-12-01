# Development

## Milestones

Development follows the milestone plan in `DetonAI.md` Section 26:

1. Foundation (current) — Rust workspace, React frontend, Postgres, Redis, config, auth, dashboard
2. LLM infrastructure
3. Static analysis
4. Sandbox infrastructure
5. Evidence pipeline
6. AI engine
7. Interactive UI
8. Distributed deployment
9. Plugin ecosystem
10. Production hardening

## Development rules (mandatory)

See `DetonAI.md` Section 27. Key rules: build real functionality, never fabricate results, never hardcode providers/stats, never expose credentials, never execute malware on the API host, never trust sample-derived content, never give AI unrestricted infrastructure access, never allow unrestricted guest networking, never equate failed analysis with benign, never mark untested milestones complete, never sacrifice isolation for convenience.

## Commands

```bash
# Rust
cargo check           # type-check workspace
cargo build           # build workspace
cargo test            # run tests
cargo clippy          # lint
cargo fmt             # format

# Frontend
cd frontend
npm run dev           # dev server
npm run build         # production build
npm run lint          # ESLint
npm run test          # Vitest

# Infrastructure
docker compose up -d  # Postgres, Redis, MinIO
```

## Testing

- Unit tests: config parsing, provider routing, hashing, file identification, event normalization, IOC extraction, evidence validation, verdict calculation, AI response validation
- Integration tests: PostgreSQL, Redis, LLM providers, WebSockets, static analysis, worker registration, job scheduling, report generation
- Security tests: auth bypass, cross-tenant access, path traversal, archive bombs, oversized uploads, secret leakage, prompt injection, unauthorized AI tool calls, network containment, VM cleanup, worker authentication

Never execute real malware in ordinary CI. Use harmless synthetic telemetry and benign test fixtures.

## QEMU/KVM

QEMU/KVM is not present in this development environment. Sandbox/VM work is gated behind a defined integration interface with the limitation documented. Install QEMU/KVM on dedicated Linux worker hosts for dynamic analysis.
