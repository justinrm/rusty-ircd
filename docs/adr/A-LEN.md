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

An oversized inbound line is detected in `rusty-ircd-protocol` and is not truncated. Numeric `417` can be encoded. Sending it, and closing the connection, are ENG-003. The registered-client regression is ENG-004.

## C-005 resolution

Resolved in ENG-002.

The inbound budget is 512 bytes, counted as the payload plus a CRLF. [Modern IRC](https://modern.ircdocs.horse/#compatibility-with-incorrect-software) says a server should handle a lone LF as a CRLF pair, so a lone LF consumes that same two-byte delimiter budget. It does not raise the payload limit from 510 bytes to 511.

- 510 payload bytes followed by CRLF are 512 bytes on the wire and are accepted.
- 510 payload bytes followed by LF are 511 bytes on the wire and are accepted.
- 511 payload bytes are oversized for either terminator. The bytes are discarded through the next LF and are not parsed.
- A lone CR is not a delimiter. Modern IRC allows that treatment and does not require it. U-IRCTEST-PREFIX remains open.

The outbound checks from this obligation are recorded in A-OUTBOUND.

## Open obligations

None. C-008 remains on A-OUTBOUND.
