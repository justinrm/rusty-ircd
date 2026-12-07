# A-NOTICE — NOTICE produces no error reply

- Status: accepted
- Date: 2026-12-06
- Identifier: A-NOTICE

## Context

Modern IRC says automatic replies must never be sent in response to `NOTICE`, including by servers, so clients and bots do not loop.

## Decision

`NOTICE` produces no error numeric and no `ERROR`.

## Alternatives

Returning `401` or `404` to `NOTICE` matches `PRIVMSG` and violates this rule.

## Consequences

Unimplemented.

## Open obligations

C-007 (ENG-005): the one-target rule in A-LISTS uses `407`. That numeric is an automatic error. ENG-005 must reconcile the two rules before `NOTICE` with a comma is implemented. Do not send `407` to `NOTICE` unless that reconciliation explicitly allows it.
