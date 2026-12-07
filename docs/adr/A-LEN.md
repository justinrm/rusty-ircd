# A-LEN — Inbound line limit

- Status: accepted
- Date: 2026-12-06
- Identifier: A-LEN

## Context

A client can send an unbounded line unless the framer caps it. Modern IRC allows `417`, truncation, or a disconnect. IRCv3 forbids truncating tags.

## Decision

An inbound line over the framing limit gets `417` and is not truncated. If the stream can no longer be framed, the connection closes. This decision does not govern outbound relay; that is A-OUTBOUND.

## Alternatives

Truncation splits UTF-8 and hides broken clients.

## Consequences

The numeric is unimplemented.

## Open obligations

C-005 (ENG-002): define the framing byte limit for both CRLF and an accepted lone LF, and complete the outbound grammar checks named in A-OUTBOUND. Do not leave the lone-LF case sharing an unstated 512-byte rule.
