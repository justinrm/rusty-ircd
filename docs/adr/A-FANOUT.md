# A-FANOUT — One QUIT or NICK per recipient

- Status: accepted
- Date: 2026-12-06
- Identifier: A-FANOUT

## Context

A user in two channels with the departing client would otherwise see two `QUIT` lines for one disconnect.

## Decision

Deliver one `QUIT` and one `NICK` to each recipient, even when several shared channels apply.

## Alternatives

Per-channel copies are easier to generate and confuse clients.

## Consequences

The routing effect is per user id, not per membership. Unimplemented.
