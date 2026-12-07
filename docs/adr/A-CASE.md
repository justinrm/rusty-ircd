# A-CASE — ASCII casemapping

- Status: accepted
- Date: 2026-12-06
- Identifier: A-CASE

## Context

Nicknames and channels are compared case-insensitively. Modern IRC says servers should avoid `rfc1459` casemapping unless linking requires it, and clients assume `rfc1459` if `CASEMAPPING` is omitted.

## Decision

Compare with `ascii` casemapping and advertise `CASEMAPPING=ascii`. The comparison function takes the mode as an argument so `rfc1459` can be added later without a second data model.

## Alternatives

`rfc1459` matches older networks and treats `[]\~` as equivalent to `{}|^`. That equivalence is not needed for a new standalone server.

## Consequences

`equivalent` and `canonical` implement `ascii` and take the mapping as an argument. `rfc1459` is not implemented. ENG-004 still advertises `CASEMAPPING=ascii`.
