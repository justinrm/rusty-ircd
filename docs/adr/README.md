# Decision records

An accepted ADR is owner-approved. P-010 is deferred and is not an accepted technology. Unresolved U-* items are in [`../roadmap.md`](../roadmap.md), not here.

| Identifier | Status | Title |
|---|---|---|
| [A-BIND](A-BIND.md) | accepted | Loopback bind only |
| [A-CASE](A-CASE.md) | accepted | ASCII casemapping |
| [A-CHAN-EMPTY](A-CHAN-EMPTY.md) | accepted | Destroy an empty channel |
| [A-CLEANUP](A-CLEANUP.md) | accepted | Guaranteed connection cleanup |
| [A-EDITION](A-EDITION.md) | accepted | Rust 2024 and toolchain pin |
| [A-EXTMSG](A-EXTMSG.md) | accepted | No external channel messages |
| [A-FANOUT](A-FANOUT.md) | accepted | One QUIT or NICK per recipient |
| [A-IDENT](A-IDENT.md) | accepted | No ident lookup |
| [A-KEEPALIVE](A-KEEPALIVE.md) | accepted | Registration deadline and registered ping |
| [A-LEN](A-LEN.md) | accepted | Inbound line limit |
| [A-LISTS](A-LISTS.md) | accepted | Target lists |
| [A-NICKRES](A-NICKRES.md) | accepted | Reserve nicknames at NICK |
| [A-NOECHO](A-NOECHO.md) | accepted | Do not echo PRIVMSG or NOTICE to the sender |
| [A-NOTICE](A-NOTICE.md) | accepted | NOTICE produces no error reply |
| [A-OP](A-OP.md) | accepted | Channel operator on create |
| [A-OUTBOUND](A-OUTBOUND.md) | accepted | Fallible outbound encoding |
| [A-PREFIX](A-PREFIX.md) | accepted | Discard client prefixes |
| [A-PUBLIC](A-PUBLIC.md) | accepted | Separate approval for public exposure |
| [A-REG](A-REG.md) | accepted | Registration and CAP |
| [A-S2S-GATE](A-S2S-GATE.md) | accepted | Distributed networking requires a new review |
| [A-SECRETS](A-SECRETS.md) | accepted | Never log secrets or message bodies |
| [A-TOOLCHAIN](A-TOOLCHAIN.md) | accepted | Toolchain bump procedure |
| [A-TOPIC](A-TOPIC.md) | accepted | Operators set the topic |
| [A-UNSAFE](A-UNSAFE.md) | accepted | Forbid unsafe Rust |
| [A-UTF8](A-UTF8.md) | accepted | UTF-8 only |
| [D-001](D-001.md) | accepted | Project name |
| [D-002](D-002.md) | accepted | Production-oriented open-source Rust IRC daemon |
| [D-003](D-003.md) | accepted | Standalone first |
| [D-004](D-004.md) | accepted | Apache License 2.0 |
| [D-005](D-005.md) | accepted | Independent implementation |
| [P-001](P-001.md) | accepted | Tokio |
| [P-002](P-002.md) | accepted | Three-crate workspace |
| [P-003](P-003.md) | accepted | Runtime-independent protocol crate |
| [P-004](P-004.md) | accepted | Single authoritative state engine |
| [P-005](P-005.md) | accepted | Bounded queues and backpressure |
| [P-006](P-006.md) | accepted | Stable internal identifiers |
| [P-007](P-007.md) | accepted | TOML configuration |
| [P-008](P-008.md) | accepted | tracing |
| [P-009](P-009.md) | accepted | rustls |
| [P-010](P-010.md) | deferred | SQLite |
| [P-011](P-011.md) | accepted | Modern IRC and IRCv3 as primary references |
| [P-012](P-012.md) | accepted | Layered tests and external conformance |
| [P-013](P-013.md) | accepted | Linux and macOS |
| [P-014](P-014.md) | accepted | Repository and executable name |

Open obligations C-001 through C-008 are inside A-LEN, A-OUTBOUND, A-CLEANUP, A-NICKRES, A-REG, A-LISTS, A-NOECHO, A-NOTICE, and A-TOPIC, and they are listed again on the roadmap milestones that must resolve them. C-005 is resolved. The others are open.
