# Architecture

Rusty-IRCd is a three-crate workspace. `rusty-ircd-protocol` frames bytes, parses and serializes IRC messages, and compares names with ASCII casemapping. It does not open sockets or store server state. `rusty-ircd-core` and the binary do not implement IRC behavior.

```text
rusty-ircd
  -> rusty-ircd-core
  -> rusty-ircd-protocol
rusty-ircd-core
  -> rusty-ircd-protocol
```

`rusty-ircd-protocol` does not depend on core, Tokio, or the binary. `rusty-ircd-core` does not depend on Tokio or the binary. The binary is the only crate that will later own the runtime, and it does not depend on Tokio.

`unsafe_code` is `forbid` for the workspace, and every member sets `[lints] workspace = true`.

## Sources of truth

- Accepted and deferred decisions: [`docs/adr/`](adr/README.md)
- This file: the current crate boundaries
- Protocol claims: [`protocol-compatibility.md`](protocol-compatibility.md)
- Milestone scope and open obligations C-001 through C-008: [`roadmap.md`](roadmap.md)
- Build and license policy: the repository README and CONTRIBUTING

An ADR wins over this file on a decision. The compatibility matrix wins over this file on a protocol claim. A `verified` ENG-002 row names a protocol-crate test. It is not a TCP session.
