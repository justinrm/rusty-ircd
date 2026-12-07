# A-BIND — Loopback bind only

- Status: accepted
- Date: 2026-12-06
- Identifier: A-BIND

## Context

The early server has no TLS and no reviewed abuse controls for a public interface.

## Decision

The listener binds `127.0.0.1` only. Startup fails for any other address. There is no configuration key that overrides this.

## Alternatives

A flag defaulting to loopback would still be one edit away from a public bind.

## Consequences

ENG-003 enforces this. A-PUBLIC is the only later path to another address.
