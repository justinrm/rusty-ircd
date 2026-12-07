# A-KEEPALIVE — Registration deadline and registered ping

- Status: accepted
- Date: 2026-12-06
- Identifier: A-KEEPALIVE

## Context

An unregistered connection and an idle registered connection both hold a slot.

## Decision

Unregistered connections die 30 seconds after accept, or 60 seconds after accept if CAP negotiation started. Traffic does not refresh that deadline. Registered connections receive `PING` after 90 seconds without an inbound line and die 30 seconds after that unanswered `PING`. The engine applies both and kills through A-CLEANUP. Constants are hardcoded until ENG-006.

## Alternatives

Refreshing the deadline on every line lets a client hold a nick by sending `CAP` forever. Using only TCP keepalive misses a stuck client that still ACKs.

## Consequences

Unimplemented. The numbers are policy and may be tuned when ENG-006 makes them configurable.
