# nsh/1 refusals: server login, escalation and roles

This page lists the server refusals at login, at escalation, and from the role table and the revocation list.

## Server refusals

### Login

A login refusal is answered `AUTH_REFUSED(<code>)`. The host refusal log
names the check ([`userland/nsh_roles/src/refusal.rs:18-20`](../../userland/nsh_roles/src/refusal.rs#L18-L20 "refusal")). The checks run in the order of the table
([`check/login.rs:30-48`](../../userland/nsh_roles/src/check/login.rs#L30-L48 "login")); the code each is told is in
[`reason.rs:26-46`](../../userland/nsh_roles/src/reason.rs#L26-L46 "reason").

| `Refusal` | Cause | Code |
|---|---|---|
| `Kind` | The grant is an escalation grant ([`login.rs:32-33`](../../userland/nsh_roles/src/check/login.rs#L32-L33 "Kind")). | `PROTOCOL` |
| `Issuer` | The issuer is not a role authority ([`check/mod.rs:44`](../../userland/nsh_roles/src/check/mod.rs#L44 "authority")). | `USER_SIG` (24) |
| `IssuerSig` | the signatures of the issuer do not both verify ([`check/mod.rs:45`](../../userland/nsh_roles/src/check/mod.rs#L45 "verify")). | `USER_SIG` (24) |
| `Subject` | The subject is not the digest of the key in `USER_AUTH` ([`login.rs:37`](../../userland/nsh_roles/src/check/login.rs#L37 "Subject")). | `USER_SIG` (24) |
| `UserSig` | The user signatures over the transcript do not both verify ([`login.rs:39-40`](../../userland/nsh_roles/src/check/login.rs#L39-L40 "UserSig")). | `USER_SIG` (24) |
| `Fleet` | The grant is for another fleet ([`login.rs:43`](../../userland/nsh_roles/src/check/login.rs#L43 "Fleet")). | `GRANT_SCOPE` (18) |
| `NotYet` | `now < not_before_ms` ([`check/mod.rs:51`](../../userland/nsh_roles/src/check/mod.rs#L51 "NotYet")). | `GRANT_TIME` (17) |
| `Expired` | `now >= not_after_ms` ([`check/mod.rs:55`](../../userland/nsh_roles/src/check/mod.rs#L55 "Expired")). | `GRANT_TIME` (17) |
| `RevocationStale` | The revocation list is not fresh ([`check/host.rs:50`](../../userland/nsh_roles/src/check/host.rs#L50 "RevocationStale")). | `REVOCATION_STALE` (20) |
| `Revoked` | The list names the grant ([`check/host.rs:53`](../../userland/nsh_roles/src/check/host.rs#L53 "Revoked")). | `GRANT_REVOKED` (19) |
| `RoleUnknown` | The table has no such role ([`check/host.rs:59`](../../userland/nsh_roles/src/check/host.rs#L59 "RoleUnknown")). | `ROLE_UNKNOWN` (21) |
| `CapUnknown` | A capability name the kernel does not have ([`check/mod.rs:61`](../../userland/nsh_roles/src/check/mod.rs#L61 "CapUnknown")). | `CAP_UNKNOWN` (23) |
| `CapsCeiling` | A capability outside the ceiling of the role ([`check/mod.rs:62`](../../userland/nsh_roles/src/check/mod.rs#L62 "CapsCeiling")). | `CAPS_CEILING` (22) |

- Every failure in the proof of the key is told `USER_SIG` ([`reason.rs:30`](../../userland/nsh_roles/src/reason.rs#L30 "UserSig")).
- `PROTOCOL` is not a login code ([`reason_sets.rs:40-41`](../../userland/nsh_wire/src/reason_sets.rs#L40-L41 "refuses_login")). A grant of the wrong kind is refused by
  the wire parser first ([`user_auth.rs:66-67`](../../userland/nsh_wire/src/user_auth.rs#L66-L67 "Base")), and answered `ABORT(PROTOCOL)`.

Implemented in: [`userland/nsh_roles/src/refusal.rs:23`](../../userland/nsh_roles/src/refusal.rs#L23 "Refusal"), [`userland/nsh_roles/src/reason.rs:26`](../../userland/nsh_roles/src/reason.rs#L26 "reason"), [`userland/nsh_roles/src/check/login.rs:30`](../../userland/nsh_roles/src/check/login.rs#L30 "login").

### Escalation

An escalation refusal is answered `ESCALATE_RESULT(<code>, 0)`
([`userland/nsh_server/src/server/escalate.rs:67`](../../userland/nsh_server/src/server/escalate.rs#L67 "expires_ms")). The checks run in the order of the table
([`check/escalate.rs:37-57`](../../userland/nsh_roles/src/check/escalate.rs#L37-L57 "Active"), [`check/approvals.rs:51-70`](../../userland/nsh_roles/src/check/approvals.rs#L51-L70 "ApprovalCount")).

| `Refusal` | Cause | Code |
|---|---|---|
| `Active` | An escalation already runs in this session ([`escalate.rs:37`](../../userland/nsh_roles/src/check/escalate.rs#L37 "Active")). | `ESC_ACTIVE` (35) |
| `Kind` | The grant is a base grant ([`escalate.rs:39-40`](../../userland/nsh_roles/src/check/escalate.rs#L39-L40 "Kind")). | `PROTOCOL` |
| `GrantSig` | The issuer is unknown, or its signatures do not both verify ([`escalate.rs:42`](../../userland/nsh_roles/src/check/escalate.rs#L42 "GrantSig")). | `GRANT_SIG` (16) |
| `Parent` | The parent is not the base grant, or the user, subject, role or fleet differ from it ([`escalate.rs:68-74`](../../userland/nsh_roles/src/check/escalate.rs#L68-L74 "parent")). | `ESC_PARENT` (32) |
| `TooLong` | The window is over one hour ([`escalate.rs:47-48`](../../userland/nsh_roles/src/check/escalate.rs#L47-L48 "MAX_ESCALATION_MS"), [`approvals.rs:31`](../../userland/nsh_roles/src/check/approvals.rs#L31 "MAX_ESCALATION_MS")). | `ESC_TOO_LONG` (34) |
| `NotYet` | `now < not_before_ms` ([`check/mod.rs:51`](../../userland/nsh_roles/src/check/mod.rs#L51 "NotYet")). | `GRANT_TIME` (17) |
| `Expired` | `now >= not_after_ms` ([`check/mod.rs:55`](../../userland/nsh_roles/src/check/mod.rs#L55 "Expired")). | `GRANT_TIME` (17) |
| `BaseEnded` | The base session has ended ([`escalate.rs:52`](../../userland/nsh_roles/src/check/escalate.rs#L52 "BaseEnded")). | `GRANT_TIME` (17) |
| `RevocationStale` | The revocation list is not fresh ([`check/host.rs:50`](../../userland/nsh_roles/src/check/host.rs#L50 "RevocationStale")). | `REVOCATION_STALE` (20) |
| `Revoked` | The list names the grant or its parent ([`escalate.rs:54`](../../userland/nsh_roles/src/check/escalate.rs#L54 "parent_id")). | `GRANT_REVOKED` (19) |
| `RoleUnknown` | The table has no such role ([`escalate.rs:55`](../../userland/nsh_roles/src/check/escalate.rs#L55 "role")). | `ROLE_UNKNOWN` (21) |
| `CapUnknown` | A capability name the kernel does not have ([`check/mod.rs:61`](../../userland/nsh_roles/src/check/mod.rs#L61 "CapUnknown")). | `CAP_UNKNOWN` (23) |
| `CapsCeiling` | A capability outside the escalation ceiling of the role ([`escalate.rs:56`](../../userland/nsh_roles/src/check/escalate.rs#L56 "escalation")). | `CAPS_CEILING` (22) |
| `ApprovalCount` | Not the number of approvals the role demands ([`approvals.rs:51`](../../userland/nsh_roles/src/check/approvals.rs#L51 "ApprovalCount")). | `ESC_APPROVAL` (33) |
| `ApprovalDuplicate` | An approver twice ([`approvals.rs:56`](../../userland/nsh_roles/src/check/approvals.rs#L56 "ApprovalDuplicate")). | `ESC_APPROVAL` (33) |
| `ApprovalOrder` | Approvers not in ascending order ([`approvals.rs:59`](../../userland/nsh_roles/src/check/approvals.rs#L59 "ApprovalOrder")). | `ESC_APPROVAL` (33) |
| `ApprovalIssuer` | The issuer approved its own grant ([`approvals.rs:62`](../../userland/nsh_roles/src/check/approvals.rs#L62 "ApprovalIssuer")). | `ESC_APPROVAL` (33) |
| `ApprovalUnknown` | The approver is not an approver in the table ([`approvals.rs:64`](../../userland/nsh_roles/src/check/approvals.rs#L64 "ApprovalUnknown")). | `ESC_APPROVAL` (33) |
| `ApprovalSubject` | The user approved their own grant ([`approvals.rs:66`](../../userland/nsh_roles/src/check/approvals.rs#L66 "ApprovalSubject")). | `ESC_APPROVAL` (33) |
| `ApprovalSig` | the signatures of an approval do not both verify ([`approvals.rs:69`](../../userland/nsh_roles/src/check/approvals.rs#L69 "ApprovalSig")). | `ESC_APPROVAL` (33) |

- The issuer failure of an escalation is told `GRANT_SIG`, since the user is
  already known ([`reason.rs:19`](../../userland/nsh_roles/src/reason.rs#L19 "GRANT_SIG")).
- `PROTOCOL` is not an escalation code ([`reason_sets.rs:46-47`](../../userland/nsh_wire/src/reason_sets.rs#L46-L47 "refuses_escalation")). A grant of the wrong kind is
  refused by the wire parser first ([`escalate.rs:30`](../../userland/nsh_wire/src/escalate.rs#L30 "Base")), and answered `ABORT(PROTOCOL)`.
- The record `ESC_REFUSED` entry carries codes from the same set as
  `ESCALATE_RESULT` refusals ([`reason_sets.rs:44-46`](../../userland/nsh_wire/src/reason_sets.rs#L44-L46 "ESC_REFUSED")).

Implemented in: [`userland/nsh_roles/src/refusal.rs:23`](../../userland/nsh_roles/src/refusal.rs#L23 "Refusal"), [`userland/nsh_roles/src/reason.rs:26`](../../userland/nsh_roles/src/reason.rs#L26 "reason"), [`userland/nsh_roles/src/check/escalate.rs:30`](../../userland/nsh_roles/src/check/escalate.rs#L30 "escalate"), [`userland/nsh_roles/src/check/approvals.rs:42`](../../userland/nsh_roles/src/check/approvals.rs#L42 "approvals").

### Role table and revocation list

These are refused whole, on the host, and never told to a peer
([`userland/nsh_roles/src/error.rs:17-18`](../../userland/nsh_roles/src/error.rs#L17-L18 "refused")). A host
whose revocation list is not fresh refuses every login and escalation
with `REVOCATION_STALE` ([`check/host.rs:47-50`](../../userland/nsh_roles/src/check/host.rs#L47-L50 "fresh")).

| `PolicyError` | Cause |
|---|---|
| `Wire(WireError)` | A length, magic, version, reserved byte or name shape is wrong ([`error.rs:35`](../../userland/nsh_roles/src/error.rs#L35 "Wire")). |
| `Range` | A count, an age, a session length, an approval count, or a revoked id of all zeros ([`error.rs:38`](../../userland/nsh_roles/src/error.rs#L38 "Range")). |
| `Order` | Keys, roles or revoked ids not strictly ascending ([`error.rs:40`](../../userland/nsh_roles/src/error.rs#L40 "Order")). |
| `Overlap` | A key is both a role authority and an approver ([`error.rs:42`](../../userland/nsh_roles/src/error.rs#L42 "Overlap")). |
| `CapUnknown` | A ceiling names a capability the kernel does not have ([`error.rs:44`](../../userland/nsh_roles/src/error.rs#L44 "CapUnknown")). |
| `CapForbidden` | A ceiling names a forbidden capability ([`error.rs:46`](../../userland/nsh_roles/src/error.rs#L46 "CapForbidden")). |
| `EmptyCeiling` | the ceiling of a role grants nothing ([`error.rs:48`](../../userland/nsh_roles/src/error.rs#L48 "EmptyCeiling")). |
| `Signer` | The signer is not the pinned key, or not a role authority of the table ([`error.rs:50`](../../userland/nsh_roles/src/error.rs#L50 "Signer"), [`check/host.rs:42`](../../userland/nsh_roles/src/check/host.rs#L42 "Signer")). |
| `Signature` | A signature does not verify ([`error.rs:52`](../../userland/nsh_roles/src/error.rs#L52 "Signature")). |
| `Fleet` | The revocation list is for another fleet ([`error.rs:54`](../../userland/nsh_roles/src/error.rs#L54 "Fleet"), [`check/host.rs:40`](../../userland/nsh_roles/src/check/host.rs#L40 "Fleet")). |
| `Replayed` | A lower table serial, or a list issued before the newest accepted ([`error.rs:57`](../../userland/nsh_roles/src/error.rs#L57 "Replayed")). |

Implemented in: [`userland/nsh_roles/src/error.rs:32`](../../userland/nsh_roles/src/error.rs#L32 "PolicyError"), [`userland/nsh_roles/src/check/host.rs:33`](../../userland/nsh_roles/src/check/host.rs#L33 "new").
