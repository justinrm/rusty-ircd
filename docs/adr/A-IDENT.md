# A-IDENT — No ident lookup

- Status: accepted
- Date: 2026-12-06
- Identifier: A-IDENT

## Context

Ident is a plaintext query back to the client host. Modern IRC uses a leading `~` when the username is unverified.

## Decision

Do not implement ident. Store the username with a leading `~`, inside `USERLEN` 12.

## Alternatives

Implementing ident adds a second protocol and a timeout on every registration.

## Consequences

The username is truncated so the tilde still fits. Unimplemented.
