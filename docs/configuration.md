# Configuration

## Configuration files

- `config/config.example.toml` — example (committed to Git)
- `config/config.toml` — active configuration (excluded from Git)
- `.env` — environment variable overrides (excluded from Git)

Environment variables use the `DETONAI__` prefix and are applied on top of the TOML file.

## Example config.toml

See `config/config.example.toml` for a fully annotated example covering:

- `[application]` — name, environment, log level
- `[server]` — host, port
- `[llm]` — default provider, timeouts, retries, streaming
- `[llm.providers.<name>]` — provider_type, invoke_url, model_name, api_key, enabled, capabilities
- `[llm.routing]` — task-to-provider mapping
- `[analysis]` — network mode, max file size, timeout
- `[security]` — TLS, external AI, external intelligence

## Provider configuration

Providers are configured declaratively in TOML and can be added, edited, removed, enabled, or disabled without source-code changes. Each provider declares its capabilities (streaming, tools) explicitly — never assume all providers support the same features.

## Secrets

- Never commit `config/config.toml` or `.env`
- API keys are masked in provider management and never written to logs
- Support secret-file references and environment overrides
- Stored secrets are encrypted where applicable
