# A-CHAN-EMPTY — Destroy an empty channel

- Status: accepted
- Date: 2026-12-06
- Identifier: A-CHAN-EMPTY

## Context

Modern IRC says a channel ceases to exist when the last client leaves, unless some other ownership feature persists it. This server has no such feature.

## Decision

When the last member leaves, the channel and its topic are destroyed.

## Alternatives

Persisting empty channels needs accounts and is out of scope.

## Consequences

ENG-005 implements this. Cleanup must drop the channel in the same transition as the last membership.
