# Security Policy

## Supported Versions

| Version | Supported |
|---------|-----------|
| 0.1.x   | :white_check_mark: |

## Reporting a Vulnerability

Please disclose security vulnerabilities responsibly. Do not file public issues for security bugs.

Email security disclosures to the maintainers. Include:

- A description of the vulnerability
- Steps to reproduce
- Affected components and versions
- Potential impact
- Suggested remediation (if any)

## Security Boundaries

DetonAI is designed around an assume-breach model:

- Malware execution occurs only on dedicated sandbox workers, never on the API host
- Guests are isolated from application infrastructure and management networks
- Network access is disabled by default (offline mode)
- VM resources (CPU, RAM, disk) are bounded
- The AI system never controls hypervisor settings, worker hosts, or credentials
- All privileged operations pass through a deterministic authorization layer

Residual risks exist; no absolute malware isolation is claimed. Defense in depth is required.

## Disclosure Policy

We will acknowledge receipt within 72 hours, provide an initial assessment within 7 days, and work toward a fix or workaround in a reasonable timeframe.
