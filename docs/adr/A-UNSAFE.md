# A-UNSAFE — Forbid unsafe Rust

- Status: accepted
- Date: 2026-12-06
- Identifier: A-UNSAFE

## Context

This daemon does not need unsafe code, and an accidental unsafe block should fail the build.

## Decision

The workspace lint `unsafe_code = "forbid"` applies to every member through `[lints] workspace = true`. An exception needs an ADR.

## Alternatives

Allowing unsafe and reviewing it by eye will miss a block in a new file.

## Consequences

ENG-001 verifies that each member inherits the lint. No unsafe code is present.
