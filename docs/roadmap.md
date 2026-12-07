# Roadmap

No dates. A milestone is not done until its acceptance criteria pass and the owner accepts the review.

Obligations C-001 through C-008 are recorded here and in the named ADRs. They are not implemented in ENG-001.

## M0 — ENG-001 — Engineering foundation

Objective: repository, toolchain, docs, ADRs, and CI. No IRC behavior.

Status: accepted by the owner on 2026-12-06. The accepted commit is `7c79a4fa69d88eafe187edb5f0e7394c67be2f64` on `main`.

- Repository: <https://github.com/justinrm/rusty-ircd>
- CI: <https://github.com/justinrm/rusty-ircd/actions/runs/47742109200>
- Independent engineering review: pass
- Independent remediation verification: pass
- Linux CI: pass
- macOS CI: pass

The four independent review findings are resolved. Acceptance of M0 authorizes ENG-002 only.

## M1 — ENG-002 — Protocol foundation

Depends on M0.

Parse and serialize with bounded framing and fallible encoding. No Tokio. Detect an oversized inbound frame, and represent and encode `417` (`ERR_INPUTTOOLONG`). Do not transmit that numeric over TCP in this milestone. Encoding it is not verification of oversized-input handling. Parse a syntactically valid client-supplied prefix without using it as the command origin. Discarding that prefix is ENG-004 (A-PREFIX).

Open before this milestone can be accepted:

- C-005, recorded in A-LEN and A-OUTBOUND. Finish outbound grammar validation: command syntax, prefix syntax, parameter count, illegal middle parameters, and embedded control characters. Define the framing byte limit for both CRLF and accepted lone-LF input.

## M2 — ENG-003 — Asynchronous networking

Depends on M1 and P-001.

Loopback TCP, framing, connection cap, read-buffer cap. No registration. Transmit `417` over TCP when an oversized frame is detected, and verify oversized-input handling on the connection. The ENG-002 encoding of `417` is not that verification.

Open before this milestone can be accepted:

- C-001, recorded in A-CLEANUP. Distinguish physical connection permits from logical IRC state. Do not release a physical permit until the socket and connection task have terminated. Bound pending lifecycle events and supervised tasks under rapid connection churn.

## M3 — ENG-004 — Registration and lifecycle

Depends on M2, A-CLEANUP, A-NICKRES, A-REG, A-KEEPALIVE, and A-SECRETS.

CAP, PASS, nick reservation, welcome burst, keepalive, and cleanup. No channels. Discard client-supplied prefixes during authoritative command processing (A-PREFIX). Include the registered-client lifecycle regression for oversized input: `417`, no truncation, and closure when the stream can no longer be framed (A-LEN).

Open before this milestone can be accepted:

- C-001, also on ENG-003, must hold for logical state as well as the socket.
- C-002, recorded in A-CLEANUP. Distinguish graceful closure from forced cancellation. Required final numerics and `ERROR` need a bounded chance to flush. A slow client must not stall cleanup.
- C-003, recorded in A-REG. Reconcile CAP 302 with IRCv3 `cap-notify`. Implicitly enable `cap-notify` for CAP 302 and accept a valid request to enable it. Leaving it off the advertisement is not the same as rejecting enablement. Verify `CAP LIST`, reply targets, version handling, and disable behavior.
- C-004, recorded in A-NICKRES. Distinguish an identical nickname request from a case-only nickname change. Decide whether the display nick updates and clients are notified while the canonical key stays the same.
- C-006, recorded in A-REG. Resolve a valid `RPL_MYINFO` when no user or channel modes exist. Do not encode an empty middle parameter and do not invent modes.
- C-008, in part, recorded in A-OUTBOUND. Realname validation belongs in this milestone, the first one that accepts `USER`.

## M4 — ENG-005 — Standalone IRC

Depends on M3. A-EXTMSG and A-TOPIC are approved.

Channel join, part, names, privmsg, notice, topic, and whois, within the approved limits. A member's topic query returns `331` when the channel has no topic, including after an operator has cleared it.

Open before this milestone can be accepted:

- C-007, recorded in A-LISTS, A-NOTICE, and A-NOECHO. Reconcile the multi-target `407` rule with `NOTICE` error suppression. Distinguish sender echo from delivery when the sender is the explicit private-message recipient.
- C-008, recorded in A-OUTBOUND and A-TOPIC. Reconcile `TOPICLEN` and the other configurable identity or content limits with the full outbound byte budget so topic notifications, query replies, and other generated messages still encode.

## M5 — ENG-006 — Security and administration

Depends on M4.

Make the limits that already exist configurable. Still loopback-only. No switch may enable a public bind.

## M6 — IRCv3 and persistence

Each extension and any persistence feature is its own authorized milestone. P-010 does not select SQLite. `message-tags` waits until tag escaping is reviewed (U-TAG-ESCAPE). `cap-notify` behavior is the C-003 obligation in ENG-004, not a claim that the capability is already implemented.

## M7 — Operational maturity

TLS, a security contact, fuzzing, irctest, and recorded client sessions. A public bind still requires the separate approval in A-PUBLIC.

## M8 — Distributed networking

Blocked by A-S2S-GATE. This roadmap does not authorize it. It needs a new architecture review and owner authorization after M7.

## Unresolved items

These are not accepted decisions:

- U-MODE-WRITE. No `MODE` command until a later milestone specifies the writes.
- U-MYINFO. The empty-mode `004` formatting problem is now obligation C-006. It stays unresolved until ENG-004 resolves it.
- U-LUSER-ZERO. Some LUSERS numeric text says "positive" while a quiet server has zero operators and zero channels. ENG-004 must record the chosen replies.
- U-IRCTEST-UTF8. Non-UTF-8 username and realname tests have not been read.
- U-IRCTEST-PREFIX. Discarding client prefixes and rejecting a lone CR may disagree with a conformance test that has not been read.
- U-TAG-ESCAPE. Message-tag escaping has not been fully reviewed.
- U-RUSTLS. rustls 0.23 versus 0.24 is unresolved until the TLS milestone.
