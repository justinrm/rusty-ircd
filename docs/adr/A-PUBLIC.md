# A-PUBLIC — Separate approval for public exposure

- Status: accepted
- Date: 2026-12-06
- Identifier: A-PUBLIC

## Context

Finishing operational work is not the same as approving a public bind.

## Decision

A non-loopback bind requires a written owner approval after M7. ENG-006 must not add the switch. Completing M7 does not grant the approval.

## Alternatives

Treating a green M7 review as permission to listen on `0.0.0.0` skips the exposure decision.

## Consequences

The README states the prohibition. Remote deployment is out of scope.
