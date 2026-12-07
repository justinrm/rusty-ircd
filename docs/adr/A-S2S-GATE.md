# A-S2S-GATE — Distributed networking requires a new review

- Status: accepted
- Date: 2026-12-06
- Identifier: A-S2S-GATE

## Context

D-003 keeps the server standalone. Early identity and routing choices can still block a later network.

## Decision

M8 cannot start from the ENG-000 architecture. It requires a new architecture review and explicit owner authorization after M7. Until then, user and channel ids stay process-local, one task owns state, and effects are addressed to user ids.

## Alternatives

Selecting TS6, P10, or a consensus algorithm now would be a distributed design this milestone forbids.

## Consequences

The roadmap lists the constraint and does not schedule the work.
