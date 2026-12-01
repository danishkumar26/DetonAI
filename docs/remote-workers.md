# Remote Workers

## Deployment Mode B

Central control plane + multiple dedicated sandbox workers.

## Worker management

- Registration, authentication (mTLS), identity, scoped credentials
- Job scheduling, health monitoring, resource management
- Evidence transfer, remote session management
- Worker registration/revocation, health monitoring, job assignment, resource tracking, interrupted-job recovery, result collection, unhealthy worker quarantine

## Security

- Worker management interfaces never exposed to public networks
- Workers validate job parameters and files before trusting them
- Local and remote workers implement the same worker interface
- Authenticated connections between workers and control plane
