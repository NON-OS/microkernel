# nsh/1 login and escalation checks

The server checks of a login and of an escalation, in order, with the
refusal each one gives. The formats they read are in
[nsh-v1-roles-formats.md](nsh-v1-roles-formats.md). The index is
[nsh-v1-roles.md](nsh-v1-roles.md).

## Login

The server checks `USER_AUTH` in this order ([`userland/nsh_roles/src/check/login.rs:30-48`](../../userland/nsh_roles/src/check/login.rs#L30-L48 "login")). The first failure refuses the
login with `AUTH_REFUSED(<reason>)` ([`userland/nsh_server/src/server/auth_end.rs:27-36`](../../userland/nsh_server/src/server/auth_end.rs#L27-L36 "refuse_login")). Each refusal is told the code of
[`reason.rs:26-46`](../../userland/nsh_roles/src/reason.rs#L26-L46 "reason").

| # | Check | Refusal | Told |
|---|---|---|---|
| 1 | The grant is a base grant ([`login.rs:32`](../../userland/nsh_roles/src/check/login.rs#L32 "Base")). | `Kind` | `PROTOCOL` |
| 2 | `issuer` is a role authority in the table ([`check/mod.rs:44`](../../userland/nsh_roles/src/check/mod.rs#L44 "authority")). | `Issuer` | `USER_SIG` |
| 3 | Both issuer signatures verify ([`check/mod.rs:45`](../../userland/nsh_roles/src/check/mod.rs#L45 "verify")). | `IssuerSig` | `USER_SIG` |
| 4 | `subject` is the key digest of the user key in `USER_AUTH` ([`login.rs:36`](../../userland/nsh_roles/src/check/login.rs#L36 "key_digest")). | `Subject` | `USER_SIG` |
| 5 | Both user signatures verify over `SHA-512("nsh/1 user-sig\0" \|\| TH(USER_AUTH without its signatures))` ([`login.rs:39`](../../userland/nsh_roles/src/check/login.rs#L39 "UserSig"), [`labels.rs:42`](../../userland/nsh_crypto/src/labels.rs#L42 "UserSig")). | `UserSig` | `USER_SIG` |
| 6 | `fleet_id` is that of the table ([`login.rs:42`](../../userland/nsh_roles/src/check/login.rs#L42 "fleet_id")). | `Fleet` | `GRANT_SCOPE` |
| 7 | `now >= not_before_ms` ([`check/mod.rs:50`](../../userland/nsh_roles/src/check/mod.rs#L50 "not_before_ms")). | `NotYet` | `GRANT_TIME` |
| 8 | `now < not_after_ms` ([`check/mod.rs:53`](../../userland/nsh_roles/src/check/mod.rs#L53 "not_after_ms")). | `Expired` | `GRANT_TIME` |
| 9 | The revocation list is fresh ([`check/host.rs:49`](../../userland/nsh_roles/src/check/host.rs#L49 "fresh")). | `RevocationStale` | `REVOCATION_STALE` |
| 10 | The list does not name `grant_id` ([`login.rs:46`](../../userland/nsh_roles/src/check/login.rs#L46 "grant_id")). | `Revoked` | `GRANT_REVOKED` |
| 11 | The table has the role ([`check/host.rs:59`](../../userland/nsh_roles/src/check/host.rs#L59 "RoleUnknown")). | `RoleUnknown` | `ROLE_UNKNOWN` |
| 12 | Every capability name is known ([`check/mod.rs:61`](../../userland/nsh_roles/src/check/mod.rs#L61 "CapUnknown")). | `CapUnknown` | `CAP_UNKNOWN` |
| 13 | The capabilities are within the ceiling of the role ([`check/mod.rs:62`](../../userland/nsh_roles/src/check/mod.rs#L62 "within")). | `CapsCeiling` | `CAPS_CEILING` |

- Checks 2 to 5 prove the key. Every failure among them is told the one
  code `USER_SIG` ([`reason.rs:30`](../../userland/nsh_roles/src/reason.rs#L30 "UserSig")). Nothing about the grant, the role or the list is judged
  before they pass, so nobody learns of them without holding the user key ([`login.rs:18-20`](../../userland/nsh_roles/src/check/login.rs#L18-L20 "proves")).
- Check 1 is told `PROTOCOL`, which `AUTH_REFUSED` cannot carry ([`reason_sets.rs:40-41`](../../userland/nsh_wire/src/reason_sets.rs#L40-L41 "refuses_login")). The wire
  parser refuses an escalation grant in `USER_AUTH` before these checks ([`user_auth.rs:66-67`](../../userland/nsh_wire/src/user_auth.rs#L66-L67 "Base")),
  and the server answers `ABORT(PROTOCOL)` ([`userland/nsh_wire/src/error.rs:56`](../../userland/nsh_wire/src/error.rs#L56 "Protocol")).

An admitted login gives the session capsule the capabilities of the grant. The
session ends at `min(not_after_ms, now + max_session_ms)` ([`login.rs:49-57`](../../userland/nsh_roles/src/check/login.rs#L49-L57 "max_session_ms")). The
`record-commands: digest` flag of the role and `H(grant)` go to the record ([`login.rs:59`](../../userland/nsh_roles/src/check/login.rs#L59 "record_digest")).

Implemented in: [`userland/nsh_roles/src/check/login.rs:30`](../../userland/nsh_roles/src/check/login.rs#L30 "login"), [`userland/nsh_roles/src/check/mod.rs:38`](../../userland/nsh_roles/src/check/mod.rs#L38 "issuer"), [`userland/nsh_roles/src/check/host.rs:48`](../../userland/nsh_roles/src/check/host.rs#L48 "revocation"), [`userland/nsh_roles/src/reason.rs:26`](../../userland/nsh_roles/src/reason.rs#L26 "reason").

## Escalation

The server checks `ESCALATE` in this order ([`userland/nsh_roles/src/check/escalate.rs:37-57`](../../userland/nsh_roles/src/check/escalate.rs#L37-L57 "Active")). The first failure is answered
`ESCALATE_RESULT(<reason>, 0)` ([`userland/nsh_server/src/server/escalate.rs:67`](../../userland/nsh_server/src/server/escalate.rs#L67 "expires_ms")). The signature of the user is the one this
session already gave ([`escalate.rs:18`](../../userland/nsh_roles/src/check/escalate.rs#L18 "signature")).

| # | Check | Refusal | Told |
|---|---|---|---|
| 1 | No escalation already runs in this session ([`escalate.rs:36`](../../userland/nsh_roles/src/check/escalate.rs#L36 "active")). | `Active` | `ESC_ACTIVE` |
| 2 | The grant is an escalation grant ([`escalate.rs:39`](../../userland/nsh_roles/src/check/escalate.rs#L39 "Escalation")). | `Kind` | `PROTOCOL` |
| 3 | `issuer` is a role authority in the table ([`escalate.rs:42`](../../userland/nsh_roles/src/check/escalate.rs#L42 "issuer")). | `GrantSig` | `GRANT_SIG` |
| 4 | Both issuer signatures verify ([`escalate.rs:42`](../../userland/nsh_roles/src/check/escalate.rs#L42 "GrantSig")). | `GrantSig` | `GRANT_SIG` |
| 5 | `parent_id` is the `grant_id` of the base grant, and `user`, `subject`, `role` and `fleet_id` are those of the base grant ([`escalate.rs:68-74`](../../userland/nsh_roles/src/check/escalate.rs#L68-L74 "parent")). | `Parent` | `ESC_PARENT` |
| 6 | `not_after_ms - not_before_ms <= 3 600 000` ([`escalate.rs:47`](../../userland/nsh_roles/src/check/escalate.rs#L47 "MAX_ESCALATION_MS"), [`approvals.rs:31`](../../userland/nsh_roles/src/check/approvals.rs#L31 "MAX_ESCALATION_MS")). | `TooLong` | `ESC_TOO_LONG` |
| 7 | `now >= not_before_ms` ([`check/mod.rs:50`](../../userland/nsh_roles/src/check/mod.rs#L50 "not_before_ms")). | `NotYet` | `GRANT_TIME` |
| 8 | `now < not_after_ms` ([`check/mod.rs:53`](../../userland/nsh_roles/src/check/mod.rs#L53 "not_after_ms")). | `Expired` | `GRANT_TIME` |
| 9 | `now` is before the base session end ([`escalate.rs:51`](../../userland/nsh_roles/src/check/escalate.rs#L51 "ends_ms")). | `BaseEnded` | `GRANT_TIME` |
| 10 | The revocation list is fresh ([`check/host.rs:49`](../../userland/nsh_roles/src/check/host.rs#L49 "fresh")). | `RevocationStale` | `REVOCATION_STALE` |
| 11 | The list names neither `grant_id` nor `parent_id` ([`escalate.rs:54`](../../userland/nsh_roles/src/check/escalate.rs#L54 "parent_id")). | `Revoked` | `GRANT_REVOKED` |
| 12 | The table has the role of the base grant ([`escalate.rs:55`](../../userland/nsh_roles/src/check/escalate.rs#L55 "role")). | `RoleUnknown` | `ROLE_UNKNOWN` |
| 13 | Every capability name is known ([`check/mod.rs:61`](../../userland/nsh_roles/src/check/mod.rs#L61 "CapUnknown")). | `CapUnknown` | `CAP_UNKNOWN` |
| 14 | The capabilities are within the escalation ceiling of the role ([`escalate.rs:56`](../../userland/nsh_roles/src/check/escalate.rs#L56 "escalation")). | `CapsCeiling` | `CAPS_CEILING` |
| 15 | The approvals hold (below) ([`escalate.rs:57`](../../userland/nsh_roles/src/check/escalate.rs#L57 "check_approvals")). | `Approval*` | `ESC_APPROVAL` |

- Because the parent must be the base grant, an escalation never
  escalates an escalation ([`escalate.rs:67`](../../userland/nsh_roles/src/check/escalate.rs#L67 "escalation")).
- The whole window is at most one hour. With `not_before_ms <= now` from
  check 7, `not_after_ms - now` is also at most one hour, and the grant
  cannot be presented again days later ([`escalate.rs:44-46`](../../userland/nsh_roles/src/check/escalate.rs#L44-L46 "window")).
- Check 2 is told `PROTOCOL`, which `ESCALATE_RESULT` cannot carry ([`reason_sets.rs:46-47`](../../userland/nsh_wire/src/reason_sets.rs#L46-L47 "refuses_escalation")). The
  wire parser refuses a base grant in `ESCALATE` before these checks ([`userland/nsh_wire/src/escalate.rs:30`](../../userland/nsh_wire/src/escalate.rs#L30 "Base")), and
  the server answers `ABORT(PROTOCOL)`.

Approvals are checked in order, each approval in turn
([`userland/nsh_roles/src/check/approvals.rs:42-74`](../../userland/nsh_roles/src/check/approvals.rs#L42-L74 "approvals")):

| Check | Refusal |
|---|---|
| The number of approvals equals the `approvals` of the role ([`approvals.rs:50`](../../userland/nsh_roles/src/check/approvals.rs#L50 "need")). | `ApprovalCount` |
| The approver is not the one before it ([`approvals.rs:55`](../../userland/nsh_roles/src/check/approvals.rs#L55 "before")). | `ApprovalDuplicate` |
| The key id of the approver is above the one before it ([`approvals.rs:58`](../../userland/nsh_roles/src/check/approvals.rs#L58 "before")). | `ApprovalOrder` |
| The approver is not the issuer ([`approvals.rs:61`](../../userland/nsh_roles/src/check/approvals.rs#L61 "issuer")). | `ApprovalIssuer` |
| The approver is a key the table lists as an approver ([`approvals.rs:64`](../../userland/nsh_roles/src/check/approvals.rs#L64 "approver")). | `ApprovalUnknown` |
| The key digest of the approver is not the `subject` of the grant ([`approvals.rs:65`](../../userland/nsh_roles/src/check/approvals.rs#L65 "subject")). | `ApprovalSubject` |
| Both halves of the approval signature verify ([`approvals.rs:68`](../../userland/nsh_roles/src/check/approvals.rs#L68 "verify")). | `ApprovalSig` |

Every approval refusal is told `ESC_APPROVAL` ([`reason.rs:42-44`](../../userland/nsh_roles/src/reason.rs#L42-L44 "EscApproval")).

An admitted escalation gives a second session capsule the
capabilities of the grant. It ends at `min(not_after_ms, base session end)`, the
hard end of the kernel ([`session.rs:56`](../../userland/nsh_roles/src/session.rs#L56 "ends_ms"), [`escalate.rs:61`](../../userland/nsh_roles/src/check/escalate.rs#L61 "ends_ms")). `ESCALATE_RESULT(OK, expires_ms)` names that end
([`userland/nsh_server/src/server/esc_answer.rs:51`](../../userland/nsh_server/src/server/esc_answer.rs#L51 "expires_ms")).
`H(grant)` goes to the record ([`esc_answer.rs:38`](../../userland/nsh_server/src/server/esc_answer.rs#L38 "hash"), [`session.rs:31-32`](../../userland/nsh_roles/src/session.rs#L31-L32 "grant_hash")).

Implemented in: [`userland/nsh_roles/src/check/escalate.rs:30`](../../userland/nsh_roles/src/check/escalate.rs#L30 "escalate"), [`userland/nsh_roles/src/check/approvals.rs:33`](../../userland/nsh_roles/src/check/approvals.rs#L33 "check_approvals"), [`userland/nsh_roles/src/reason.rs:26`](../../userland/nsh_roles/src/reason.rs#L26 "reason"), [`userland/nsh_roles/src/session.rs:51`](../../userland/nsh_roles/src/session.rs#L51 "Escalation").
