# A-TOPIC — Operators set the topic

- Status: accepted
- Date: 2026-12-06
- Identifier: A-TOPIC

## Context

Modern IRC says most servers protect the topic, and that a protected topic requires channel permission to change. This server has no settable `+t` yet.

## Decision

Any member may query the topic. Only a channel operator may set or clear it. A non-member gets `442`. A non-operator change gets `482`.

## Alternatives

Letting any member set the topic avoids `482` and loses the usual protection. Advertising `+t` without `MODE` would claim a settable mode.

## Consequences

The owner approved this with ENG-001. Unimplemented.

## Open obligations

C-008 (ENG-005): the approved `TOPICLEN` of 390 must still leave room for the server prefix and the topic notification. If 390 does not encode, the limit shrinks. Do not ship a topic the encoder must reject.
