# A-OUTBOUND — Fallible outbound encoding

- Status: accepted
- Date: 2026-12-06
- Identifier: A-OUTBOUND

## Context

A legal inbound `PRIVMSG` can exceed 512 bytes after the server adds `nick!user@host`. The serializer must not invent a truncation policy on its own.

## Decision

`encode` fails on NUL, CR, LF, an illegal middle parameter, or a line over 512 bytes including CRLF. It does not truncate. Relayed `PRIVMSG` and `NOTICE` may shorten only the trailing text, on a UTF-8 boundary. `NAMES` splits on nick boundaries. `005` splits on whole tokens. Nickname length is rejected. Username is truncated to `USERLEN` because Modern IRC requires that once the token is advertised. The host is the peer IP, at most 45 bytes.

## Alternatives

One global truncation rule would cut nicks and numerics. Accepting oversize outbound lines breaks clients that enforce 512.

## Consequences

`encode` fails on an invalid command, an invalid source, more than 15 parameters, a non-final parameter that is empty or contains a space or starts with `:`, embedded NUL, CR, or LF, or a line over 512 bytes including CRLF. It does not truncate. Callers fit trailing text on a UTF-8 boundary before encoding. Identity limits and relay splitting stay in ENG-004 and ENG-005.

## Open obligations

C-005 is resolved. The checks above are in `encode`. Parsing still accepts more than 15 parameters, which is the Modern IRC rule for readers; this crate refuses to send more than 15.

C-008 (ENG-004 and ENG-005): reconcile `TOPICLEN` and the other identity and content limits with the full outbound byte budget so topic notifications, query replies, and other generated messages still encode. Realname validation belongs in ENG-004, the first milestone that accepts `USER`.
