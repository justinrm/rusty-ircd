# Agents

Read these before changing the repository:

- [`docs/architecture.md`](docs/architecture.md)
- [`docs/adr/README.md`](docs/adr/README.md)
- [`docs/roadmap.md`](docs/roadmap.md)
- [`docs/protocol-compatibility.md`](docs/protocol-compatibility.md)
- [`CONTRIBUTING.md`](CONTRIBUTING.md)

ENG-002, the protocol foundation, is implemented and is not accepted. Do not start ENG-003 unless the owner authorizes it. Do not implement Tokio, sockets, registration, command execution, server state, channels, TLS, persistence, or configuration parsing.

Decisions live in `docs/adr/`. Protocol claims live in `docs/protocol-compatibility.md`. A row there is not support until its verification status is `verified`. `unsafe` is forbidden by the workspace lint. Secrets and message bodies are never logged once logging exists; see A-SECRETS.
