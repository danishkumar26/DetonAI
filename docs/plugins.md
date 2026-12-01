# Plugins

## Plugin SDK

A versioned plugin SDK supports extension types:

- Static analyzers, file parsers, AI agents
- Threat intelligence connectors, detection rules
- Evidence collectors, report generators, custom analysis modules

Each plugin declares: name, version, description, supported interfaces, permissions, dependencies, configuration schema.

## Security

Plugins run in controlled process boundaries or other restricted execution environments. Plugins never receive unrestricted access to worker hosts. Plugin compatibility validation and lifecycle management are enforced.
