# A-REG — Registration and CAP

- Status: accepted
- Date: 2026-12-06
- Identifier: A-REG

## Context

Welcome must happen once, and capability negotiation must be able to hold it. Advertisements must match implemented behavior.

## Decision

Registration is one state transition. `CAP LS` or `CAP REQ` suspends it until `CAP END`. `CAP END` after welcome is ignored. `CAP REQ` is atomic. The offered set is empty, so a request that names an unknown capability is `NAK`. The highest CAP version is stored. `004` advertises no mode letters until modes exist. `005` lists only implemented tokens. `PASS` rules: ignored when no password is configured; otherwise the last `PASS` before both `NICK` and `USER` is checked, a mismatch is `464` and close, and a later `PASS` is `462`. A second `USER` before welcome replaces the identity. Welcome order is `001` through `005`, then the LUSERS numerics, then MOTD or `422`.

## Alternatives

Completing registration on `NICK`+`USER` while `CAP LS` is outstanding breaks IRCv3 clients. Advertising `cap-notify` before the server can send `NEW` and `DEL` would claim behavior it does not have. C-003 narrows that alternative: omission is not rejection.

## Consequences

Basic CAP is part of ENG-004, not a later milestone. The empty advertisement is unimplemented.

## Open obligations

C-003 (ENG-004): reconcile this decision with IRCv3 `cap-notify`. Implicitly enable `cap-notify` for CAP 302 and handle a valid request to enable it. Optional omission from advertisements is not equivalent to rejecting its enablement. Verify `CAP LIST`, reply targets, version handling, and disable behavior.

C-006 (ENG-004): resolve valid `RPL_MYINFO` formatting when no user or channel modes exist. Do not encode an invalid empty middle parameter and do not invent unsupported modes. U-MYINFO remains unresolved until that formatting is chosen.
