# Threat Model

## Assets protected

- Analysis samples (potentially confidential malware)
- Collected evidence and investigation results
- LLM provider API keys and credentials
- User accounts, tenants, and RBAC state
- Sandbox worker hosts and hypervisor
- Application control plane and database

## Threat actors

- Malicious samples attempting guest-to-host escape
- Compromised sandbox workers
- Insider tenants attempting cross-tenant access
- Attackers targeting the control plane API
- Supply-chain compromise of dependencies

## Threats and mitigations

| Threat | Mitigation |
|--------|------------|
| Guest-to-host VM escape | Dedicated KVM workers, no host mounts, restricted devices, resource limits, VM cleanup |
| Malware executing on API host | Execution prohibited on API host; sandbox workers only |
| Unrestricted guest networking | Network disabled by default; offline/simulated/controlled modes; gateway-enforced policy |
| AI exfiltrating evidence | Evidence delimited; provider credentials never exposed to models; offline mode blocks external calls |
| Cross-tenant sample access | Tenant isolation, RBAC, sample ownership, authorization layer |
| Credential leakage | Secrets never in logs, never committed, masked in UI, encrypted storage |
| Prompt injection from sample text | Sample-derived text treated as untrusted; output validation; evidence references |
| Supply-chain attack | Dependency auditing, secret scanning, code scanning in CI |

## Assumptions

- Sandbox worker hosts are physically secured and kept patched
- Administrators configure mTLS for remote workers
- Control plane is not exposed directly to public networks

## Review cadence

The threat model is reviewed with each milestone and before any production release.
