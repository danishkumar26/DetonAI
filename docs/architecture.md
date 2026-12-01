# DetonAI Architecture

## Overview

DetonAI is a modular, service-oriented malware analysis platform with clearly defined security boundaries. Malware execution never occurs on the API server or in the user's browser.

## Data flow

```
USER
  v
React + TypeScript Web App
  v
Rust API Gateway (Axum)
  v
+-- AuthN/AuthZ, Sample Management, Analysis Job Manager
+-- Worker Scheduler, AI Orchestrator, Provider Manager
+-- Evidence Engine, Report Generator, WebSocket/SSE Gateway, Audit Service
  v
PostgreSQL + Redis + Object Storage
  v
Analysis Queue
  v
+-- Static Analysis Workers   +-- Sandbox Workers (QEMU/KVM VMs)
      +-- File Parser           +-- Worker Agent, VM Manager
      +-- YARA                  +-- Disposable VMs, Guest Monitoring
      +-- Hashing, Metadata     +-- Network Inspection
  v
Evidence Normalization and Correlation
  v
AI Orchestration Engine (8 agents)
  v
Final Investigation and Report
```

## Core components

| Component | Responsibility |
|-----------|----------------|
| API Gateway (Axum) | REST/WebSocket API, auth, routing, request IDs |
| Sample Management | Upload, validation, hashing, object storage |
| Analysis Job Manager | Job lifecycle, status transitions, scheduling |
| Worker Scheduler | Assigns jobs to static/sandbox workers |
| AI Orchestrator | Routes tasks to agents, manages providers |
| Provider Manager | LLM provider configuration, health, routing |
| Evidence Engine | Normalized event collection and storage |
| Report Generator | JSON/HTML/PDF report output |
| Static Analysis Workers | PE/ELF parsing, YARA, strings, entropy |
| Sandbox Workers | QEMU/KVM VM lifecycle, guest monitoring, network inspection |
| Audit Service | Immutable audit log of privileged operations |

## Security boundaries

- Malware execution occurs only on dedicated sandbox workers, isolated from application services
- The AI system never controls hypervisor settings, worker hosts, credentials, or security policy
- All guest-to-host communication is explicitly restricted
- Guest network access is disabled by default (offline mode)
- Every privileged operation passes through a deterministic authorization layer

## Deployment modes

- **Mode A — Local self-hosted:** Backend, frontend, Postgres, Redis, object storage, local LLM endpoint, local sandbox worker on one machine
- **Mode B — Control plane + remote workers:** Central control plane with multiple authenticated sandbox workers (mTLS), job scheduling, health monitoring, evidence transfer

## Technology stack

Backend: Rust, Tokio, Axum, Serde, SQLx, Tower, Rustls, Tracing, UUID, Chrono
Frontend: React, TypeScript, Vite, Tailwind CSS, shadcn/ui, TanStack Query, Zustand
Sandbox: QEMU/KVM, libvirt, disposable VM snapshots, noVNC/WebRTC
Analysis: YARA, SHA256/SHA512, PE/ELF parsing, Suricata, PCAP, eBPF
Infrastructure: PostgreSQL, Redis, S3-compatible object storage, Docker Compose

## Repository structure

See spec Section 25. Clear module and service boundaries are maintained across `backend/`, `crates/`, `agents/`, `plugins/`, `monitoring/`, `frontend/`, `config/`, `migrations/`, `deployment/`, `docs/`, `tests/`.
