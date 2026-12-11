# nsh/1 login and escalation checks

The server checks of a login and of an escalation, in order, with the
refusal each one gives. The formats they read are in
[nsh-v1-roles-formats.md](nsh-v1-roles-formats.md). The index is
[nsh-v1-roles.md](nsh-v1-roles.md).

## Login

The server checks `USER_AUTH` in this order. The first failure refuses the
login with `AUTH_REFUSED(<reason>)`.

| # | Check | Refusal | Told |
|---|---|---|---|
| 1 | The grant is a base grant. | `Kind` | `PROTOCOL` |
| 2 | `issuer` is a role authority in the table. | `Issuer` | `USER_SIG` |
| 3 | Both issuer signatures verify. | `IssuerSig` | `USER_SIG` |
| 4 | `subject` is the key digest of the user key in `USER_AUTH`. | `Subject` | `USER_SIG` |
| 5 | Both user signatures verify over `SHA-512("nsh/1 user-sig\0" \|\| TH(USER_AUTH without its signatures))`. | `UserSig` | `USER_SIG` |
| 6 | `fleet_id` is that of the table. | `Fleet` | `GRANT_SCOPE` |
| 7 | `now >= not_before_ms`. | `NotYet` | `GRANT_TIME` |
| 8 | `now < not_after_ms`. | `Expired` | `GRANT_TIME` |
| 9 | The revocation list is fresh. | `RevocationStale` | `REVOCATION_STALE` |
| 10 | The list does not name `grant_id`. | `Revoked` | `GRANT_REVOKED` |
| 11 | The table has the role. | `RoleUnknown` | `ROLE_UNKNOWN` |
| 12 | Every capability name is known. | `CapUnknown` | `CAP_UNKNOWN` |
| 13 | The capabilities are within the ceiling of the role. | `CapsCeiling` | `CAPS_CEILING` |

- Checks 2 to 5 prove the key. Every failure among them is told the one
  code `USER_SIG`. Nothing about the grant, the role or the list is judged
  before they pass, so nobody learns of them without holding the user key.
- Check 1 is told `PROTOCOL`, which `AUTH_REFUSED` cannot carry. The wire
  parser refuses an escalation grant in `USER_AUTH` before these checks,
  and the server answers `ABORT(PROTOCOL)`.

An admitted login gives the session capsule the capabilities of the grant. The
session ends at `min(not_after_ms, now + max_session_ms)`. The
`record-commands: digest` flag of the role and `H(grant)` go to the record.

Implemented in: `userland/nsh_roles/src/check/login.rs`, `userland/nsh_roles/src/check/mod.rs`, `userland/nsh_roles/src/check/host.rs`, `userland/nsh_roles/src/reason.rs`.

## Escalation

The server checks `ESCALATE` in this order. The first failure is answered
`ESCALATE_RESULT(<reason>, 0)`. The signature of the user is the one this
session already gave.

| # | Check | Refusal | Told |
|---|---|---|---|
| 1 | No escalation already runs in this session. | `Active` | `ESC_ACTIVE` |
| 2 | The grant is an escalation grant. | `Kind` | `PROTOCOL` |
| 3 | `issuer` is a role authority in the table. | `GrantSig` | `GRANT_SIG` |
| 4 | Both issuer signatures verify. | `GrantSig` | `GRANT_SIG` |
| 5 | `parent_id` is the `grant_id` of the base grant, and `user`, `subject`, `role` and `fleet_id` are those of the base grant. | `Parent` | `ESC_PARENT` |
| 6 | `not_after_ms - not_before_ms <= 3 600 000`. | `TooLong` | `ESC_TOO_LONG` |
| 7 | `now >= not_before_ms`. | `NotYet` | `GRANT_TIME` |
| 8 | `now < not_after_ms`. | `Expired` | `GRANT_TIME` |
| 9 | `now` is before the base session end. | `BaseEnded` | `GRANT_TIME` |
| 10 | The revocation list is fresh. | `RevocationStale` | `REVOCATION_STALE` |
| 11 | The list names neither `grant_id` nor `parent_id`. | `Revoked` | `GRANT_REVOKED` |
| 12 | The table has the role of the base grant. | `RoleUnknown` | `ROLE_UNKNOWN` |
| 13 | Every capability name is known. | `CapUnknown` | `CAP_UNKNOWN` |
| 14 | The capabilities are within the escalation ceiling of the role. | `CapsCeiling` | `CAPS_CEILING` |
| 15 | The approvals hold (below). | `Approval*` | `ESC_APPROVAL` |

- Because the parent must be the base grant, an escalation never
  escalates an escalation.
- The whole window is at most one hour. With `not_before_ms <= now` from
  check 7, `not_after_ms - now` is also at most one hour, and the grant
  cannot be presented again days later.
- Check 2 is told `PROTOCOL`, which `ESCALATE_RESULT` cannot carry. The
  wire parser refuses a base grant in `ESCALATE` before these checks, and
  the server answers `ABORT(PROTOCOL)`.

Approvals are checked in order, each approval in turn:

| Check | Refusal |
|---|---|
| The number of approvals equals the `approvals` of the role. | `ApprovalCount` |
| The approver is not the one before it. | `ApprovalDuplicate` |
| The key id of the approver is above the one before it. | `ApprovalOrder` |
| The approver is not the issuer. | `ApprovalIssuer` |
| The approver is a key the table lists as an approver. | `ApprovalUnknown` |
| The key digest of the approver is not the `subject` of the grant. | `ApprovalSubject` |
| Both halves of the approval signature verify. | `ApprovalSig` |

Every approval refusal is told `ESC_APPROVAL`.

An admitted escalation gives a second session capsule the
capabilities of the grant. It ends at `min(not_after_ms, base session end)`, the
hard end of the kernel. `ESCALATE_RESULT(OK, expires_ms)` names that end.
`H(grant)` goes to the record.

Implemented in: `userland/nsh_roles/src/check/escalate.rs`, `userland/nsh_roles/src/check/approvals.rs`, `userland/nsh_roles/src/reason.rs`, `userland/nsh_roles/src/session.rs`.
