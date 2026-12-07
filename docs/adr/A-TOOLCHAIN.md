# A-TOOLCHAIN — Toolchain bump procedure

- Status: accepted
- Date: 2026-12-06
- Identifier: A-TOOLCHAIN

## Context

A toolchain bump mixed into a feature change hides a compiler regression. CI pins `dtolnay/rust-toolchain` by full commit SHA. The revision in `.github/workflows/ci.yml` requires a `toolchain` input and does not read `rust-toolchain.toml`. An empty input makes that step exit. The workflow can therefore drift from the repository pin unless a bump updates both.

## Decision

A bump is its own change. It updates `rust-toolchain.toml`, the workspace `rust-version`, and the `toolchain` input in `.github/workflows/ci.yml` together, keeps both Linux and macOS CI green, and names the upstream Rust release in the commit message. It does not include behavior changes. The action SHA stays pinned. The workflow `components` input stays the same list as `rust-toolchain.toml`, because that action does not read the file.

## Alternatives

Floating `stable` in CI avoids the procedure and makes failures unreproducible. Omitting the workflow `toolchain` input would leave the compiler only in `rust-toolchain.toml`, but the pinned action exits when that input is empty.

## Consequences

CONTRIBUTING.md points here for the bump and holds the local verification procedure. This ADR is the source of truth for how the pin moves.
