# A-UTF8 — UTF-8 only

- Status: accepted
- Date: 2026-12-06
- Identifier: A-UTF8

## Context

Modern IRC recommends UTF-8 and also describes a Latin-1 fallback. A new server can refuse the fallback and say so.

## Decision

Reject byte sequences that are not UTF-8. Advertise `UTF8ONLY`. Do not decode invalid input as Latin-1.

## Alternatives

The Hybrid UTF-8-then-Latin-1 fallback accepts more historical clients and mislabels bytes.

## Consequences

`Message::parse` rejects bytes that are not UTF-8. It does not decode them as Latin-1. Advertising `UTF8ONLY` is ENG-004. U-IRCTEST-UTF8 remains open: the non-UTF-8 irctest cases have not been read. A failure there is recorded before it is treated as a defect.
