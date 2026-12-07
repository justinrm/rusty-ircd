# A-NOECHO — Do not echo PRIVMSG or NOTICE to the sender

- Status: accepted
- Date: 2026-12-06
- Identifier: A-NOECHO

## Context

IRCv3 `echo-message` says the server must send `PRIVMSG` and `NOTICE` back to the sender only when that capability is enabled. It is not offered.

## Decision

The sender does not receive their own channel or private `PRIVMSG` or `NOTICE`.

## Alternatives

Always echoing would implement `echo-message` without advertising it.

## Consequences

Unimplemented.

## Open obligations

C-007 (ENG-005): when the sender is the explicit private-message recipient, distinguish sender echo from delivery. A message addressed to oneself is delivery to that user, not the echo the capability adds.
