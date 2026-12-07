# A-LISTS — Target lists

- Status: accepted
- Date: 2026-12-06
- Identifier: A-LISTS

## Context

Modern IRC requires `JOIN` parameters to be processed as lists, and clients assume `JOIN` and `PART` accept lists even when `TARGMAX` is absent. Other commands default to one target.

## Decision

Advertise `TARGMAX=JOIN:4,PART:4,PRIVMSG:1,NOTICE:1,NAMES:1,WHOIS:1`. `JOIN` and `PART` accept up to four comma-separated targets. A comma in `PRIVMSG` or `NOTICE` is `407` and no delivery.

## Alternatives

Rejecting `JOIN` lists would violate the specification. Accepting multi-target `PRIVMSG` in ENG-005 widens fanout before C-007 is resolved.

## Consequences

Unimplemented.

## Open obligations

C-007 (ENG-005): reconcile this `407` rule with A-NOTICE, which forbids an automatic error reply to `NOTICE`. The same obligation covers sender echo when the sender is the explicit private-message recipient; see A-NOECHO.
