# Contributing

Contributions are licensed under the Apache License 2.0 in [`LICENSE`](LICENSE). There is no separate contributor agreement.

Do not add IRC behavior, Tokio, listeners, or parsers beyond the milestone the owner has authorized in [`docs/roadmap.md`](docs/roadmap.md).

## Local verification

This section is the authoritative local development and verification procedure. The README links here and does not repeat it.

[`rust-toolchain.toml`](rust-toolchain.toml) pins Rust 1.100.1, including rustfmt and clippy. rustup selects that pin. A Rust installed without rustup, including Homebrew's `rustc` and `cargo`, does not. When both are installed, search the rustup proxies first:

```sh
export PATH="$HOME/.cargo/bin:$PATH"
```

Confirm the active toolchain, and confirm the executables are those proxies:

```sh
rustup show active-toolchain
command -v rustc
command -v cargo
rustc --version
cargo --version
```

`rustup show active-toolchain` must name `1.100.1`. Both `command -v` lines must be under `$HOME/.cargo/bin`. `rustc --version` and `cargo --version` must report that same toolchain.

`cargo deny` is cargo-deny 0.22.3. It is installed with Cargo and is not a workspace dependency. The same `PATH` order selects the `cargo-deny` installed under `$HOME/.cargo/bin`. Install it when `cargo deny --version` does not report `0.22.3`:

```sh
cargo install cargo-deny --version 0.22.3 --locked
cargo deny --version
```

Then run:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo build --workspace --locked
cargo deny check
cargo tree --workspace
```

CI runs the same `cargo fmt`, `cargo clippy`, `cargo test`, `cargo build`, and `cargo deny check` commands. It does not run `cargo tree`.

## Toolchain updates

The procedure is decided in [`docs/adr/A-TOOLCHAIN.md`](docs/adr/A-TOOLCHAIN.md). That ADR is the source of truth. The steps are:

1. Change the toolchain pin together: [`rust-toolchain.toml`](rust-toolchain.toml), every workspace `rust-version` (inherited from the workspace package), and the `toolchain` input in [`.github/workflows/ci.yml`](.github/workflows/ci.yml).
2. Do not mix the bump with a behavior change.
3. Run the local verification procedure above on the new toolchain.
4. Require both Linux and macOS CI jobs to pass.
5. Name the upstream Rust release in the commit message.

The workflow pins `dtolnay/rust-toolchain` at commit `df2a88e9fe4098bad09cb42c3dec7187f15861fc`. That revision requires a `toolchain` input and exits if the input is empty. It does not read `rust-toolchain.toml`. The workflow repeats the channel for that reason, and a bump updates the input in the same change. The action SHA stays pinned. `components` repeats the `rustfmt` and `clippy` list from `rust-toolchain.toml` and changes only when that list changes.

## Dependencies and licenses

[`deny.toml`](deny.toml) is enforced by `cargo deny check` (cargo-deny 0.22.3).

Allowed dependency licenses are Apache-2.0 (including the LLVM exception), MIT, BSD-2-Clause, BSD-3-Clause, ISC, Unicode-3.0, Unicode-DFS-2016, and Zlib. Anything else fails the check. First-party crates are Apache-2.0.

A new license, a git dependency, or a second copy of a crate requires this file to change in the same commit. GPL, LGPL, and AGPL dependencies are out of policy unless an ADR accepts that specific crate. Vulnerability advisories fail the check. Yanked crates fail (`yanked = "deny"`). Unsound crates fail for the whole graph (`unsound = "all"`). Unmaintained crates fail for the whole graph, including transitive dependencies (`unmaintained = "all"`). That is stricter than cargo-deny's default of `workspace`, which fails only a direct dependency of a workspace crate. The `ignore` list is empty. A future exception is one explicit `ignore` entry, with a written justification and owner approval in the same change. Do not add a broad advisory exemption, weaken the other dependency checks, or extend the license allowlist to silence a failure. The graph is checked for Linux and macOS on x86_64 and aarch64, which matches the supported platforms.

ENG-001 and ENG-002 have no external application dependencies. A dependency added later has to satisfy this file and `deny.toml`. Path dependencies inside the workspace carry `version = "0.0.0"`, matching the workspace package version, because a versionless path dependency is a wildcard and `deny.toml` rejects wildcards.
