# A-EXTMSG — No external channel messages

- Status: accepted
- Date: 2026-12-06
- Identifier: A-EXTMSG

## Context

Modern IRC says most servers create channels with no external messages. This server has no `MODE` command, so the policy has to be fixed rather than a settable `+n`.

## Decision

A client that is not a member of a channel cannot send to it. `PRIVMSG` gets `404`. `NOTICE` gets nothing, per A-NOTICE.

## Alternatives

Allowing external messages is the historical default without `+n` and is easier to abuse. Advertising `+n` without a `MODE` command would claim a settable mode.

## Consequences

The owner approved this with ENG-001. The behavior is still unimplemented and waits for ENG-005.
