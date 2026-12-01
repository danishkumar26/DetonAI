# Contributing to DetonAI

Thank you for wanting to contribute to DetonAI. This is a security-sensitive project — malware analysis, sandboxing, and AI orchestration all carry risk. Please read the contribution guidelines before submitting changes.

## How to contribute

1. Fork the repository and create a feature branch from `main`.
2. Implement your change, following the development rules in `DetonAI.md` Section 27.
3. Add or update tests for new functionality.
4. Run `cargo fmt`, `cargo clippy`, and `cargo test` for Rust; run frontend lint and tests.
5. Open a pull request with a clear description of what changed and why.

## Development rules (mandatory)

1. Build real functionality rather than placeholders.
2. Never fabricate analysis results.
3. Never hardcode dashboard statistics or LLM providers.
4. Never expose API credentials.
5. Never execute malware on the API host.
6. Never trust sample-derived content.
7. Never give AI unrestricted infrastructure access.
8. Never allow unrestricted guest networking.
9. Never equate failed analysis with benign verdicts.
10. Never mark untested milestones complete.
11. Never sacrifice isolation for convenience.
12. Prefer established, maintained security tools.
13. Use typed Rust structures and implement database migrations.
14. Write security tests alongside sensitive features.
15. Document security limitations.

## Code of conduct

See [`CODE_OF_CONDUCT.md`](CODE_OF_CONDUCT.md).

## Security

Never commit real malware samples, API keys, or secrets. See [`SECURITY.md`](SECURITY.md).
