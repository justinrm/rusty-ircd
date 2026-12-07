# A-CLEANUP — Guaranteed connection cleanup

- Status: accepted
- Date: 2026-12-06
- Identifier: A-CLEANUP

## Context

A disconnect that only tries to enqueue itself on the command queue is lost when that queue is full, which leaves a nickname and a connection slot behind.

## Decision

The engine frees logical state itself when it kills a connection, then cancels the task. A supervisor sends one lifecycle event when the task actually ends, including panic and abort. `remove` is idempotent. Connection ids are not reused. `Drop` plus `try_send` is not the cleanup path. The engine does no network I/O.

## Alternatives

A drop guard cannot block and cannot reserve a slot in Tokio's command channel. Supervision alone waits until a stuck task notices. Both the immediate logical removal and the supervised physical exit are required.

## Consequences

ENG-004 implements this. ENG-001 does not.

## Open obligations

C-001 (ENG-003 and ENG-004): distinguish physical connection permits from logical IRC state. Do not release a physical permit until the socket and the connection task have terminated. Bound pending lifecycle events and supervised tasks under rapid connection churn.

C-002 (ENG-004): distinguish graceful closure from forced cancellation. Required final numerics and `ERROR` need a bounded chance to flush. A slow client must not stall cleanup.
