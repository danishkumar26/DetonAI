# Security

## Security model

DetonAI uses an **assume-breach** security model. Every sample and guest environment is treated as potentially hostile. No absolute malware isolation is claimed; defense in depth is required, and residual risks are documented.

## Host isolation

- Dedicated Linux worker hosts with hardware virtualization (QEMU/KVM)
- Disposable VMs from verified clean snapshots
- Hardened hypervisors with restricted virtual devices
- No host filesystem mounts, no shared folders, no shared credentials
- No exposed management sockets, no unrestricted clipboard, no unnecessary USB passthrough
- Bounded CPU, RAM, disk, and execution limits
- VM cleanup and snapshot restoration after each analysis
- The control plane, database, AI services, and secrets never run inside a malware execution guest

## Network isolation

Default: completely offline. Three explicit modes:

- **Offline mode:** No outbound network, no access to application infrastructure or host management networks
- **Simulated mode:** Controlled mock DNS, simulated HTTP services, synthetic responses, captures attempted communications, no unrestricted external access
- **Controlled research mode:** Disabled by default, requires administrator authorization, dedicated isolated inspection gateway with destination/protocol/DNS restrictions, private-network blocking, cloud metadata blocking, connection limits, traffic monitoring, egress logging

The gateway enforces policy independently of AI.

## File isolation

- Validate uploaded files; prevent path traversal and archive bombs
- Limit file size; use random object IDs; store outside webroot
- Encrypt sensitive storage; apply strict access control; audit downloads
- Use short-lived authorized URLs; never execute files on the API server

## AI security

- Treat sample-derived text as untrusted; prevent prompt injection
- Delimit sample evidence; validate model output; require evidence references
- Restrict agent tools; never expose credentials to models; never execute AI-generated host commands
- Require policy approval for investigation actions

## Multi-user security

- Tenant isolation; RBAC; private analysis sessions; sample ownership
- Resource quotas; audit logging; secure sessions; rate limiting; worker authorization

## API authentication configuration

Set `DETONAI_JWT_SECRET` to a random secret of at least 32 bytes. Configure users with `DETONAI_USERS_JSON`, a JSON array of records containing `id`, `username`, `password_hash` (bcrypt), `role` (`admin`, `analyst`, or `viewer`), and `tenant_id`. The existing single-admin environment variables `DETONAI_ADMIN_USER` and `DETONAI_ADMIN_PASSWORD_HASH` remain supported. The API has no default credentials.

Set `DETONAI_ALLOWED_ORIGINS` to a comma-separated list of exact browser origins. Login allows 10 attempts per source IP per minute, and authenticated API requests are limited to 120 per IP per minute. JWT revocations are written to `DETONAI_REVOKED_TOKENS_FILE`, defaulting to `data/revoked-tokens.json`; keep that file on persistent storage. This local revocation file is suitable for a single API instance only.

Current sample and analysis endpoints are placeholders without a resource database. Resource ownership and tenant filtering must be added when persistent sample and analysis storage is implemented. Public health endpoints do not have per-IP rate limiting.

## AI never controls

- Hypervisor settings, worker host commands, network containment, credentials, application infrastructure, security policy, or other users' samples

## Documented threat model

See [`docs/threat-model.md`](threat-model.md).

## Residual risks

No malware sandbox can guarantee absolute isolation. Operators must assess residual risk and apply additional hardening appropriate to their threat model.
