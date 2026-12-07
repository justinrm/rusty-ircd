# A-PREFIX — Discard client prefixes

- Status: accepted
- Date: 2026-12-06
- Identifier: A-PREFIX

## Context

A client-supplied prefix would let that client forge `nick!user@host`.

## Decision

Ignore any prefix on a client message. Every outbound prefix is built from state the server owns.

## Alternatives

Relaying the client prefix matches some broken tests and is a spoof.

## Consequences

Parsing retains a syntactically valid client source and does not treat that source as the origin of the command. Discarding it during command processing is ENG-004. U-IRCTEST-PREFIX remains open until the relevant tests are read.
