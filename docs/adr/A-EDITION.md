# A-EDITION — Rust 2024 and toolchain pin

- Status: accepted
- Date: 2026-12-06
- Identifier: A-EDITION

## Context

The Rust project ships security fixes for the latest stable only. This is an application, not a library with downstream users on older compilers.

## Decision

Edition 2024. `rust-toolchain.toml` and `rust-version` are 1.100.1. The application MSRV equals that pin.

## Alternatives

Tracking floating `stable` makes CI unreproducible. Supporting an older compiler has no consumer.

## Consequences

Local and CI builds use 1.100.1. Homebrew Rust does not honor `rust-toolchain.toml`. See A-TOOLCHAIN for how the pin moves.
