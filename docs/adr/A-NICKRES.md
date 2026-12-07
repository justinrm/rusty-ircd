# A-NICKRES — Reserve nicknames at NICK

- Status: accepted
- Date: 2026-12-06
- Identifier: A-NICKRES

## Context

If the nickname becomes owned only at welcome, two clients can both pass `NICK` during capability negotiation.

## Decision

An accepted `NICK` reserves the case-mapped key immediately, including during incomplete registration. Pending reservations are invisible to `WHOIS`, `NAMES`, `PRIVMSG`, and the registered-user counts. `253` counts those connections. A `433` leaves the existing reservation in place. Welcome promotes the reservation. Every cleanup path releases it.

## Alternatives

Reserving only at welcome loses the race. The squatting cost of early reservation is bounded by the connection cap and the registration deadline.

## Consequences

The identical-nick case is not fully closed. See the obligation below.

## Open obligations

C-004 (ENG-004): distinguish an identical nickname request from a case-only nickname change. Evaluate updating the display nickname and notifying affected clients while preserving the same canonical key. The earlier note that a same-key `NICK` is always a silent no-op is not settled until C-004 is resolved.
