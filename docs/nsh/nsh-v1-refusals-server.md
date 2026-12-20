# nsh/1 refusals: server login, escalation and roles

This page lists the server refusals at login, at escalation, and from the role table and the revocation list.

## Server refusals

### Login

A login refusal is answered `AUTH_REFUSED(<code>)`. The host refusal log
names the check.

| `Refusal` | Cause | Code |
|---|---|---|
| `Kind` | The grant is an escalation grant. | `PROTOCOL` |
| `Issuer` | The issuer is not a role authority. | `USER_SIG` (24) |
| `IssuerSig` | the signatures of the issuer do not both verify. | `USER_SIG` (24) |
| `Subject` | The subject is not the digest of the key in `USER_AUTH`. | `USER_SIG` (24) |
| `UserSig` | The user signatures over the transcript do not both verify. | `USER_SIG` (24) |
| `Fleet` | The grant is for another fleet. | `GRANT_SCOPE` (18) |
| `NotYet` | `now < not_before_ms`. | `GRANT_TIME` (17) |
| `Expired` | `now >= not_after_ms`. | `GRANT_TIME` (17) |
| `RevocationStale` | The revocation list is not fresh. | `REVOCATION_STALE` (20) |
| `Revoked` | The list names the grant. | `GRANT_REVOKED` (19) |
| `RoleUnknown` | The table has no such role. | `ROLE_UNKNOWN` (21) |
| `CapUnknown` | A capability name the kernel does not have. | `CAP_UNKNOWN` (23) |
| `CapsCeiling` | A capability outside the ceiling of the role. | `CAPS_CEILING` (22) |

- Every failure in the proof of the key is told `USER_SIG`.
- `PROTOCOL` is not a login code. A grant of the wrong kind is refused by
  the wire parser first, and answered `ABORT(PROTOCOL)`.

Implemented in: `userland/nsh_roles/src/refusal.rs`, `userland/nsh_roles/src/reason.rs`, `userland/nsh_roles/src/check/login.rs`.

### Escalation

An escalation refusal is answered `ESCALATE_RESULT(<code>, 0)`.

| `Refusal` | Cause | Code |
|---|---|---|
| `Active` | An escalation already runs in this session. | `ESC_ACTIVE` (35) |
| `Kind` | The grant is a base grant. | `PROTOCOL` |
| `GrantSig` | The issuer is unknown, or its signatures do not both verify. | `GRANT_SIG` (16) |
| `Parent` | The parent is not the base grant, or the user, subject, role or fleet differ from it. | `ESC_PARENT` (32) |
| `TooLong` | The window is over one hour. | `ESC_TOO_LONG` (34) |
| `NotYet` | `now < not_before_ms`. | `GRANT_TIME` (17) |
| `Expired` | `now >= not_after_ms`. | `GRANT_TIME` (17) |
| `BaseEnded` | The base session has ended. | `GRANT_TIME` (17) |
| `RevocationStale` | The revocation list is not fresh. | `REVOCATION_STALE` (20) |
| `Revoked` | The list names the grant or its parent. | `GRANT_REVOKED` (19) |
| `RoleUnknown` | The table has no such role. | `ROLE_UNKNOWN` (21) |
| `CapUnknown` | A capability name the kernel does not have. | `CAP_UNKNOWN` (23) |
| `CapsCeiling` | A capability outside the escalation ceiling of the role. | `CAPS_CEILING` (22) |
| `ApprovalCount` | Not the number of approvals the role demands. | `ESC_APPROVAL` (33) |
| `ApprovalDuplicate` | An approver twice. | `ESC_APPROVAL` (33) |
| `ApprovalOrder` | Approvers not in ascending order. | `ESC_APPROVAL` (33) |
| `ApprovalIssuer` | The issuer approved its own grant. | `ESC_APPROVAL` (33) |
| `ApprovalUnknown` | The approver is not an approver in the table. | `ESC_APPROVAL` (33) |
| `ApprovalSubject` | The user approved their own grant. | `ESC_APPROVAL` (33) |
| `ApprovalSig` | the signatures of an approval do not both verify. | `ESC_APPROVAL` (33) |

- The issuer failure of an escalation is told `GRANT_SIG`, since the user is
  already known.
- `PROTOCOL` is not an escalation code. A grant of the wrong kind is
  refused by the wire parser first, and answered `ABORT(PROTOCOL)`.
- The record `ESC_REFUSED` entry carries codes from the same set as
  `ESCALATE_RESULT` refusals.

Implemented in: `userland/nsh_roles/src/refusal.rs`, `userland/nsh_roles/src/reason.rs`, `userland/nsh_roles/src/check/escalate.rs`, `userland/nsh_roles/src/check/approvals.rs`.

### Role table and revocation list

These are refused whole, on the host, and never told to a peer. A host
whose revocation list is not fresh refuses every login and escalation
with `REVOCATION_STALE`.

| `PolicyError` | Cause |
|---|---|
| `Wire(WireError)` | A length, magic, version, reserved byte or name shape is wrong. |
| `Range` | A count, an age, a session length, an approval count, or a revoked id of all zeros. |
| `Order` | Keys, roles or revoked ids not strictly ascending. |
| `Overlap` | A key is both a role authority and an approver. |
| `CapUnknown` | A ceiling names a capability the kernel does not have. |
| `CapForbidden` | A ceiling names a forbidden capability. |
| `EmptyCeiling` | the ceiling of a role grants nothing. |
| `Signer` | The signer is not the pinned key, or not a role authority of the table. |
| `Signature` | A signature does not verify. |
| `Fleet` | The revocation list is for another fleet. |
| `Replayed` | A lower table serial, or a list issued before the newest accepted. |

Implemented in: `userland/nsh_roles/src/error.rs`, `userland/nsh_roles/src/check/host.rs`.
