# nsh/1 session frames: reason codes

This page lists the reason codes, which frame may carry which, and what a wire refusal tells the peer.

## Reason codes

A reason is a `u16`. An unknown code is refused, not shown as a number.

| Code | Name | Group |
|---|---|---|
| 0 | `OK` | success |
| 1 | `PROTOCOL` | session |
| 2 | `VERSION` | session |
| 3 | `POLICY` | session |
| 4 | `LIMIT` | session |
| 5 | `BUSY` | session |
| 6 | `UNATTESTED` | host |
| 7 | `UNENROLLED` | host |
| 16 | `GRANT_SIG` | grant |
| 17 | `GRANT_TIME` | grant |
| 18 | `GRANT_SCOPE` | grant |
| 19 | `GRANT_REVOKED` | grant |
| 20 | `REVOCATION_STALE` | grant |
| 21 | `ROLE_UNKNOWN` | grant |
| 22 | `CAPS_CEILING` | grant |
| 23 | `CAP_UNKNOWN` | grant |
| 24 | `USER_SIG` | grant |
| 32 | `ESC_PARENT` | escalation |
| 33 | `ESC_APPROVAL` | escalation |
| 34 | `ESC_TOO_LONG` | escalation |
| 35 | `ESC_ACTIVE` | escalation |

### Which frame may carry which

| Carrier | Codes allowed |
|---|---|
| plaintext `ABORT` (before keys) | 2, 5, 6, 7 |
| sealed `ABORT` | 1 to 5 |
| `AUTH_REFUSED` | 16 to 24 |
| `ESCALATE_RESULT` | 0 (with `expires_ms` ≠ 0); 16 to 24 and 32 to 35 (with `expires_ms` = 0) |
| record entry `ESC_REFUSED` | 16 to 24, 32 to 35 |

A code outside the set of its carrier is refused (`PROTOCOL`). A peer cannot end
a session "because the grant expired", or refuse a login "because of the
version".

| Code | Plain `ABORT` | Sealed `ABORT` | `AUTH_REFUSED` | `ESCALATE_RESULT` | `ESC_REFUSED` |
|---|---|---|---|---|---|
| 0 `OK` | | | | yes | |
| 1 `PROTOCOL` | | yes | | | |
| 2 `VERSION` | yes | yes | | | |
| 3 `POLICY` | | yes | | | |
| 4 `LIMIT` | | yes | | | |
| 5 `BUSY` | yes | yes | | | |
| 6 `UNATTESTED` | yes | | | | |
| 7 `UNENROLLED` | yes | | | | |
| 16 to 24 | | | yes | yes | yes |
| 32 to 35 | | | | yes | yes |

### What a wire refusal is told

| Wire refusal | Told |
|---|---|
| The version of a hello or suite | `VERSION` |
| A buffer of the encoder too small for the frame | `LIMIT` |
| Anything else: short, trailing, oversize, reserved, magic, body version, unknown type, out of order, value out of range | `PROTOCOL` |

What each server-side and client-side refusal is told is in
[nsh-v1-refusals.md](nsh-v1-refusals.md).

Implemented in: `userland/nsh_wire/src/reason.rs`, `userland/nsh_wire/src/reason_sets.rs`, `userland/nsh_wire/src/error.rs`, `userland/nsh_wire/src/session_codes.rs`, `userland/nsh_wire/src/escalate_result.rs`, `userland/nsh_wire/src/record/body.rs`.
