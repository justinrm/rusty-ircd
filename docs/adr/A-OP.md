# A-OP — Channel operator on create

- Status: accepted
- Date: 2026-12-06
- Identifier: A-OP

## Context

Modern IRC makes the first joiner of a normal channel a channel operator. It does not require the server to hand that status to someone else when the operator leaves.

## Decision

The first member is a channel operator. There is no automatic transfer. A channel may have zero operators. `NAMES` shows `@`. The `MODE` command is not implemented (U-MODE-WRITE).

## Alternatives

Transferring op on part is extra policy. Implementing `MODE` in ENG-005 would advertise letters the server cannot honestly change.

## Consequences

Operator state exists only as membership data until a later milestone specifies `MODE`.
