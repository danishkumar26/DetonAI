# DetonAI Repository Audit

**Repository:** https://github.com/danishkumar26/DetonAI  
**Branch:** main  
**Audit date:** 2026-12-01  
**Audited against:** au.md (Repository Audit and Implementation Correction)

---

## Executive Summary

The repository contains a well-structured Rust workspace and React frontend with real implementations in several core areas (LLM providers, static analysis, evidence engine, AI agents, frontend UI). However, critical gaps exist:

- **No database integration** — PostgreSQL is referenced in docs and docker-compose but `sqlx` is not in the workspace and no repository layer exists
- **No authentication or authorization** — all API endpoints are open
- **No rate limiting or input validation** on any endpoint
- **Three route modules exist but are never mounted** in `main.rs` (analyses, samples, workers)
- **Placeholder endpoints** for analyses, samples, workers, AI analyze/chat return empty arrays or 501
- **Hardcoded Docker credentials** in docker-compose.yml
- **Evidence engine is in-memory only** (BTreeMap, not PostgreSQL)
- **VM manager and dynamic analysis are stubs** (QEMU not available, documented)
- **IMPLEMENTATION_SUMMARY.md makes incorrect claims** that stubs are "completed"

---

## Critical Issues (Must Fix Before Public Exposure)

| # | Issue | Location | Severity |
|---|-------|----------|----------|
| C1 | **No authentication** — any API endpoint is accessible without credentials | `backend/src/main.rs`, all route modules | Critical |
| C2 | **No authorization** — no tenant isolation, no sample ownership checks | All route modules | Critical |
| C3 | **Hardcoded Docker credentials** — `POSTGRES_USER=detonai`, `POSTGRES_PASSWORD=detonai`, `MINIO_ROOT_USER=detonai`, `MINIO_ROOT_PASSWORD=detonai` | `docker-compose.yml` lines 7-8, 36-37 | Critical |
| C4 | **No rate limiting** — all endpoints vulnerable to abuse | `backend/src/main.rs` | Critical |
| C5 | **No input validation** — sample upload, provider config, analysis creation accept arbitrary JSON without schema validation | `backend/src/samples.rs`, `backend/src/ai.rs`, `backend/src/analyses.rs` | Critical |
| C6 | **API keys could leak** — provider configs stored in-memory, no encryption at rest, no masking in logs | `crates/ai-orchestrator/src/lib.rs` (ProviderManager stores `ProviderConfig` with `api_key`) | Critical |
| C7 | **Three route modules not mounted** — `analyses`, `samples`, `workers` routers exist but are never added to the Axum app | `backend/src/main.rs` lines 114-118 | Critical |
| C8 | **No secrets management** — API keys stored plaintext in ProviderConfig HashMap, no secret-file reference support | `crates/ai-orchestrator/src/lib.rs` | Critical |

---

## High-Priority Issues

| # | Issue | Location | Severity |
|---|-------|----------|----------|
| H1 | **No persistent storage** — EvidenceEngine uses in-memory BTreeMap, all data lost on restart | `crates/evidence-engine/src/lib.rs` | High |
| H2 | **No database integration** — `sqlx` not in workspace, no migrations, no repository layer | `Cargo.toml` (workspace), `backend/Cargo.toml` | High |
| H3 | **Placeholder endpoints** — `analyses`, `samples`, `workers` routes return empty arrays/NOT_FOUND; `ai/analyze` and `ai/chat` return 501 | `backend/src/analyses.rs`, `backend/src/samples.rs`, `backend/src/workers.rs`, `backend/src/ai.rs` | High |
| H4 | **No YARA integration** — `yara_matches` always empty Vec | `crates/static-analysis/src/lib.rs` line 133 | High |
| H5 | **No guest monitoring** — Sysmon/ETW/eBPF not integrated, dynamic analysis returns empty events | `crates/dynamic-analysis/src/lib.rs` | High |
| H6 | **No PCAP/network capture** — `capture_network()` returns error | `crates/dynamic-analysis/src/lib.rs` | High |
| H7 | **No file upload handling** — `upload_sample` accepts JSON but no multipart file handling, no size validation, no path traversal prevention | `backend/src/samples.rs` | High |
| H8 | **CI dependency audit suppresses errors** — `|| true` on `cargo audit` and `npm audit` | `.github/workflows/ci.yml` lines 91, 97 | High |
| H9 | **No SQLx dependency** — workspace Cargo.toml has no `sqlx`, `backend/Cargo.toml` has no database driver | `Cargo.toml` workspace deps | High |
| H10 | **No audit logging** — privileged operations not logged | All backend route modules | High |

---

## Incomplete Features

| # | Feature | Status | Location |
|---|---------|--------|----------|
| I1 | Persistent storage (PostgreSQL) | Interface only — types defined, no DB layer | `crates/common/src/types.rs` (types only), `crates/evidence-engine/src/lib.rs` (in-memory) |
| I2 | Sample upload & management | Placeholder — endpoint accepts JSON, no file handling | `backend/src/samples.rs` |
| I3 | Analysis job lifecycle | Placeholder — returns empty arrays | `backend/src/analyses.rs` |
| I4 | Worker registration & mTLS | Placeholder — returns static responses | `backend/src/workers.rs` |
| I5 | AI analyze/chat | 501 Not Implemented | `backend/src/ai.rs` lines 83-102 |
| I6 | YARA scanning | Always empty | `crates/static-analysis/src/lib.rs` line 133 |
| I7 | Guest monitoring (Sysmon/ETW/eBPF) | Not integrated | `crates/dynamic-analysis/src/lib.rs` |
| I8 | VM lifecycle (QEMU/KVM) | Stub — QEMU not available | `crates/vm-manager/src/lib.rs` |
| I9 | Plugin SDK | Empty struct | `crates/plugin-sdk/src/lib.rs` |
| I10 | Report generation | Empty struct | `crates/reporting/src/lib.rs` |
| I11 | Security policy engine | Empty struct | `crates/security-policy/src/lib.rs` |
| I12 | Worker agent | Empty struct | `crates/worker-agent/src/lib.rs` |
| I13 | Analysis core | Empty struct | `crates/analysis-core/src/lib.rs` |

---

## Incorrect Claims in Documentation

| # | Document | Claim | Reality |
|---|----------|-------|---------|
| D1 | `IMPLEMENTATION_SUMMARY.md` | "Milestone 1 — Foundation ✅" with `crates/vm-manager` listed as completed | vm-manager is a stub; QEMU not available |
| D2 | `IMPLEMENTATION_SUMMARY.md` | "Milestone 4 — Sandbox Infrastructure ✅" | VM manager is interface-only; dynamic-analysis returns empty events |
| D3 | `IMPLEMENTATION_SUMMARY.md` | "Milestone 5 — Evidence Pipeline ✅" with full storage/retrieval | EvidenceEngine is in-memory only (BTreeMap), not PostgreSQL |
| D4 | `IMPLEMENTATION_SUMMARY.md` | "Milestone 6 — AI Engine ✅" with all agents implemented | Agents have real logic but no integration with backend (analyze/chat are 501) |
| D5 | `IMPLEMENTATION_SUMMARY.md` | "Milestone 8 — Distributed Deployment: mTLS authentication interface defined" | No mTLS implementation exists; workers.rs is placeholder |
| D6 | `IMPLEMENTATION_SUMMARY.md` | Verification table shows all checks passing | Verified locally, but CI has `|| true` on security audits (suppressed) |
| D7 | `docs/installation.md` | Mentions `sqlx migration framework` but `sqlx` is not in workspace dependencies | No sqlx dependency exists |
| D8 | `IMPLEMENTATION_SUMMARY.md` | Git history shows clean milestones | Some commits squash multiple concerns; no per-feature atomic commits |

---

## Files Requiring Modification

### Critical Security (fix first)
1. `backend/src/main.rs` — Add auth middleware, rate limiting, mount missing routes
2. `backend/src/ai.rs` — Add auth protection to provider endpoints
3. `backend/src/samples.rs` — Add auth, validation, file upload handling
4. `backend/src/analyses.rs` — Add auth, validation
5. `backend/src/workers.rs` — Add auth, mTLS
6. `docker-compose.yml` — Remove hardcoded credentials, use env vars
7. `.env.example` — Add secure placeholder values
8. `crates/ai-orchestrator/src/lib.rs` — Encrypt/mask API keys, add secret-file support
9. `.github/workflows/ci.yml` — Remove `|| true` from dependency audits

### Persistent Storage
10. `Cargo.toml` (workspace) — Add `sqlx` dependency
11. `backend/Cargo.toml` — Add `sqlx` with postgres features
12. `backend/src/main.rs` — Add database connection pool, migration runner
13. `migrations/` — Create SQL migration files for all tables
14. `crates/evidence-engine/src/lib.rs` — Replace BTreeMap with PostgreSQL-backed storage
15. New: `crates/storage/` or `backend/src/db/` — Repository layer

### LLM System Completion
16. `backend/src/ai.rs` — Implement `analyze` and `chat` endpoints (connect to agents)
17. `crates/ai-orchestrator/src/lib.rs` — Wire agents into ModelRouter, add agent execution

### Sandbox Infrastructure
18. `crates/vm-manager/src/lib.rs` — Add QEMU/KVM integration (mock-safe if QEMU unavailable)
19. `crates/dynamic-analysis/src/lib.rs` — Connect to VM manager, implement guest monitoring

### Docker & Deployment
20. `docker-compose.yml` — Separate local/dev/control-plane/worker profiles, health checks
21. `backend/Dockerfile` — May need to exist (referenced in container.yml)

### CI/CD
22. `.github/workflows/ci.yml` — Add frontend production build step, remove `|| true`

---

## Proposed Correction Plan

Per au.md Section 11, work in small verifiable milestones:

**Phase 1: Critical Security (immediate)**
- Fix C1-C8: auth, authorization, rate limiting, validation, mount routes, remove hardcoded creds, secret protection

**Phase 2: Persistent Storage**
- Add sqlx, create migrations, implement repository layer, migrate EvidenceEngine to PostgreSQL

**Phase 3: LLM System Completion**
- Implement `analyze` and `chat` endpoints, wire all 8 agents through ModelRouter

**Phase 4: Sandbox Infrastructure**
- QEMU/KVM integration with mock-safe fallback, guest monitoring, PCAP capture

**Phase 5: Evidence Collection**
- Connect guest monitoring sources, timeline correlation, IOC extraction

**Phase 6: Docker & Deployment**
- Separate compose profiles, reproducible startup, health checks

**Phase 7: CI/CD & Documentation**
- Fix CI audits, add frontend build step, correct IMPLEMENTATION_SUMMARY.md and docs

---

## Immediate Next Step

Fix critical security issues (C1-C8) first per au.md Section 2: "Do not expose the application publicly until these requirements are satisfied."

The plan file has been saved. Please review the plan and confirm which execution approach you prefer:

- **Subagent-driven** - A fresh subagent implements each task with independent review
- **Native** - I implement every task in this session, then one final review

Given the high interdependency of security fixes (auth middleware affects all routes), I recommend **Native** execution for speed, with a final whole-branch review.