# Agents

Read these before changing the repository:

- [`docs/architecture.md`](docs/architecture.md)
- [`docs/adr/README.md`](docs/adr/README.md)
- [`docs/roadmap.md`](docs/roadmap.md)
- [`docs/protocol-compatibility.md`](docs/protocol-compatibility.md)
- [`CONTRIBUTING.md`](CONTRIBUTING.md)

The current authorized milestone is ENG-001, the engineering foundation. Do not implement IRC framing, parsing, encoding, networking, registration, commands, server state, channels, TLS, persistence, or configuration parsing. Do not start ENG-002 unless the owner authorizes it.

Decisions live in `docs/adr/`. Protocol claims live in `docs/protocol-compatibility.md`. A row there is not support until its verification status is `verified`. `unsafe` is forbidden by the workspace lint. Secrets and message bodies are never logged once logging exists; see A-SECRETS.
