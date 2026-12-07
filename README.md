# Rusty-IRCd

Rusty-IRCd is an independent IRC daemon written in Rust.

The protocol crate frames inbound lines, parses and serializes messages, and compares names with ASCII casemapping. The binary does not listen. The server does not register clients or keep channel state. It is not suitable for public deployment, and it must not be exposed beyond loopback until a later milestone and a separate written owner approval.

## Build

Install Rust with [rustup](https://rustup.rs/). The committed [`rust-toolchain.toml`](rust-toolchain.toml) selects Rust 1.100.1. A Rust installed without rustup, including Homebrew's `rustc`, does not honor that pin. When both are installed, the local verification procedure puts the rustup proxies first.

That procedure is authoritative in [Local verification](CONTRIBUTING.md#local-verification). It checks the active toolchain and runs the workspace format, lint, test, build, dependency, and tree commands. This file does not repeat them.

The `rusty-ircd` binary exits without listening.

## Layout

- [`crates/rusty-ircd`](crates/rusty-ircd) depends on core and protocol.
- [`crates/rusty-ircd-core`](crates/rusty-ircd-core) depends on protocol.
- [`crates/rusty-ircd-protocol`](crates/rusty-ircd-protocol) depends on neither.

## Documents

| Document | What it decides |
|---|---|
| [`docs/adr/`](docs/adr/README.md) | Accepted decisions, and the deferred status of P-010 |
| [`docs/architecture.md`](docs/architecture.md) | Current crate boundaries |
| [`docs/protocol-compatibility.md`](docs/protocol-compatibility.md) | Planned protocol behavior and its evidence |
| [`docs/roadmap.md`](docs/roadmap.md) | Milestone order and open obligations |
| [`CONTRIBUTING.md`](CONTRIBUTING.md) | License, local verification, toolchain bumps, and dependency policy |

If two documents disagree, the ADR wins for a decision and the compatibility matrix wins for a protocol claim.

## License

[Apache License 2.0](LICENSE).
