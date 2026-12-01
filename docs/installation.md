# Installation

## Prerequisites

- Rust 1.100+ (stable)
- Node 20+ and npm
- PostgreSQL 16+
- Redis 7+
- Docker and Docker Compose (for infrastructure)
- QEMU/KVM (for sandbox execution — see note below)

## Quick start (local self-hosted, Mode A)

```bash
# Clone the repository
git clone https://github.com/danishkumar26/DetonAI.git
cd DetonAI

# Configure the application
cp config/config.example.toml config/config.toml
cp .env.example .env
# Edit config/config.toml and .env with your settings

# Start infrastructure (PostgreSQL, Redis, MinIO)
docker compose up -d

# Run database migrations
# (applied via sqlx migration framework at startup or via CLI)

# Build and run the backend
cargo run --package detonai-backend

# In another terminal, start the frontend
cd frontend
npm install
npm run dev

# Open http://localhost:5173
```

## QEMU/KVM note

QEMU/KVM is required for dynamic analysis (sandbox workers). It is **not** part of the Docker Compose stack because hardware virtualization must run on dedicated Linux worker hosts. If QEMU is unavailable, static analysis and the AI engine still function; dynamic execution is gated behind a clearly-defined integration interface with the limitation documented.

## Offline mode

Set `allow_external_ai = false` and `allow_external_intelligence = false` in `config/config.toml` to prevent all external AI and threat-intelligence calls.
