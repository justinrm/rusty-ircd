# A-SECRETS — Never log secrets or message bodies

- Status: accepted
- Date: 2026-12-06
- Identifier: A-SECRETS

## Context

An earlier draft allowed passwords at debug level and also said `PASS` is never logged. Those statements contradict.

## Decision

Passwords, `PASS` arguments, SASL material, authentication tokens, and private keys never appear in logs, `Debug`, tracing fields, error text, or panic payloads. Raw lines, message bodies, topics, and realnames are not logged at any level. Connection id, peer address, nick, command name, numeric, and disconnect class may be logged.

## Alternatives

Debug logging of message text helps and also stores private conversation. It is rejected.

## Consequences

ENG-003 is the first milestone with logs. ENG-001 has none. Secret types, when they exist, must redact `Debug`.
