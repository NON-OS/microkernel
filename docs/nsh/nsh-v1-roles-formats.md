# nsh/1 grants, role table and revocation list

The grant of the user, the host role table and the revocation list. Times are
`u64` milliseconds of the clock of the host itself; integers are little-endian.
The index is [nsh-v1-roles.md](nsh-v1-roles.md).

## nsh-grant/1

A grant names the role of a user for a while. A base grant opens a session. An
escalation grant names more capabilities, for at most one hour, under a
base grant, and may carry approvals from others ([`types.rs:17-19`](../../userland/nsh_wire/src/grant/types.rs#L17-L19 "nsh-grant")).

| Field | Size | Rule |
|---|---|---|
| magic | 4 | `NSHG` ([`types.rs:24`](../../userland/nsh_wire/src/grant/types.rs#L24 "GRANT_MAGIC")) |
| version | `u16` | 1 ([`types.rs:25`](../../userland/nsh_wire/src/grant/types.rs#L25 "GRANT_VERSION")) |
| kind | `u8` | 1 base, 2 escalation ([`rules.rs:30-34`](../../userland/nsh_wire/src/grant/rules.rs#L30-L34 "kind")) |
| reserved | `u8` | 0 ([`rules.rs:35`](../../userland/nsh_wire/src/grant/rules.rs#L35 "zero")) |
| `grant_id` | 16 | not all zeros ([`parse.rs:33`](../../userland/nsh_wire/src/grant/parse.rs#L33 "nonzero")) |
| `parent_id` | 16 | base: all zeros; escalation: not all zeros and not `grant_id` ([`rules.rs:44-49`](../../userland/nsh_wire/src/grant/rules.rs#L44-L49 "parent")) |
| `fleet_id` | 16 | not all zeros ([`enrol.rs:53-54`](../../userland/nsh_wire/src/enrol.rs#L53-L54 "fleet")) |
| `subject` | 64 | key digest of the `HybridPublic` of the user ([`types.rs:41-42`](../../userland/nsh_wire/src/grant/types.rs#L41-L42 "SHA")) |
| `user` | `bytes8(1..32)` | user name shape ([`parse.rs:37`](../../userland/nsh_wire/src/grant/parse.rs#L37 "MAX_USER")) |
| `role` | `bytes8(1..16)` | role name shape ([`parse.rs:38`](../../userland/nsh_wire/src/grant/parse.rs#L38 "MAX_ROLE")) |
| `caps` | capability list | 1 to 64 names, ascending ([`cap_names.rs:50-58`](../../userland/nsh_wire/src/cap_names.rs#L50-L58 "MAX_CAPS"), [`parse.rs:42`](../../userland/nsh_wire/src/grant/parse.rs#L42 "is_empty")) |
| `not_before_ms` | `u64` | less than `not_after_ms` ([`parse.rs:42`](../../userland/nsh_wire/src/grant/parse.rs#L42 "not_before_ms")) |
| `not_after_ms` | `u64` | |
| `issuer` | 32 | key id of a role authority ([`mod.rs:44`](../../userland/nsh_roles/src/check/mod.rs#L44 "authority")) |
| `sig` | `HybridSig`, 3373 | ([`keys.rs:28`](../../userland/nsh_wire/src/keys.rs#L28 "HYBRID_SIG_LEN")) |
| approval count | `u8` | 0 to 2; 0 for a base grant ([`approval.rs:58-59`](../../userland/nsh_wire/src/grant/approval.rs#L58-L59 "MAX_APPROVALS")) |
| approvals | count × 3405 | each `approver: 32` (key id), `sig: HybridSig` ([`approval.rs:28`](../../userland/nsh_wire/src/grant/approval.rs#L28 "APPROVAL_LEN")) |

- **Signed bytes:** every field from `magic` up to and including `issuer` ([`parse.rs:45-46`](../../userland/nsh_wire/src/grant/parse.rs#L45-L46 "issuer")).
- **Issuer signature:** `SHA-512("nsh/1 grant\0" || signed bytes)`, both
  halves, by the role authority `issuer` names ([`mod.rs:36-45`](../../userland/nsh_roles/src/check/mod.rs#L36-L45 "grant")).
- **Approval signature:** `SHA-512("nsh/1 approve\0" || SHA-512("nsh/1 grant\0" || signed bytes))`,
  both halves, by the approver ([`approvals.rs:34`](../../userland/nsh_roles/src/check/approvals.rs#L34 "Approve")).
- **`H(grant)`:** SHA-512 of the signed bytes and `sig`. Approvals are left
  out, since the issuer did not sign them ([`session.rs:29-32`](../../userland/nsh_roles/src/session.rs#L29-L32 "grant")).
- An approval comes from someone other than the issuer. Two approvals name
  two approvers in strictly ascending key id order, so one set of
  approvals has one encoding ([`approval.rs:65-66`](../../userland/nsh_wire/src/grant/approval.rs#L65-L66 "issuer")).
- The largest grant is 12 516 bytes ([`user_auth.rs:29-42`](../../userland/nsh_wire/src/user_auth.rs#L29-L42 "MAX_GRANT")).

Implemented in: [`userland/nsh_wire/src/grant/types.rs:35`](../../userland/nsh_wire/src/grant/types.rs#L35 "Grant"), [`userland/nsh_wire/src/grant/parse.rs:30`](../../userland/nsh_wire/src/grant/parse.rs#L30 "parse"), [`userland/nsh_wire/src/grant/rules.rs:23`](../../userland/nsh_wire/src/grant/rules.rs#L23 "head"), [`userland/nsh_wire/src/grant/approval.rs:52`](../../userland/nsh_wire/src/grant/approval.rs#L52 "approvals"), [`userland/nsh_roles/src/session.rs:31`](../../userland/nsh_roles/src/session.rs#L31 "grant_hash").

## nsh-policy/1

The host role table. It is trusted only once its signature verifies
under the key id the host pins ([`verify.rs:28-29`](../../userland/nsh_roles/src/policy/verify.rs#L28-L29 "verify")).

| Field | Size | Rule |
|---|---|---|
| magic | 4 | `NSHP` ([`mod.rs:35`](../../userland/nsh_roles/src/policy/mod.rs#L35 "POLICY_MAGIC")) |
| version | `u16` | 1 ([`mod.rs:36`](../../userland/nsh_roles/src/policy/mod.rs#L36 "POLICY_VERSION")) |
| reserved | 2 | zero ([`parse.rs:43`](../../userland/nsh_roles/src/policy/parse.rs#L43 "preamble")) |
| `fleet_id` | 16 | not all zeros ([`parse.rs:44`](../../userland/nsh_roles/src/policy/parse.rs#L44 "fleet")) |
| `serial` | `u64` | |
| `issued_ms` | `u64` | |
| `revocation_max_age_ms` | `u64` | 1 to 86 400 000 (24 h) ([`mod.rs:43`](../../userland/nsh_roles/src/policy/mod.rs#L43 "MAX_REVOCATION_AGE_MS"), [`parse.rs:46`](../../userland/nsh_roles/src/policy/parse.rs#L46 "within")) |
| role authorities | `u8` count (1 to 8), then that many `HybridPublic` | strictly ascending by key id ([`parse.rs:47`](../../userland/nsh_roles/src/policy/parse.rs#L47 "MAX_AUTHORITIES"), [`keys.rs:39`](../../userland/nsh_roles/src/policy/keys.rs#L39 "Order")) |
| approvers | `u8` count (0 to 16), then that many `HybridPublic` | strictly ascending by key id ([`parse.rs:48`](../../userland/nsh_roles/src/policy/parse.rs#L48 "MAX_APPROVERS")) |
| roles | `u8` count (1 to 16), then each role | strictly ascending by name ([`role.rs:44-49`](../../userland/nsh_roles/src/policy/role.rs#L44-L49 "MAX_ROLES")) |
| `signer` | 32 | key id ([`parse.rs:51`](../../userland/nsh_roles/src/policy/parse.rs#L51 "signer")) |
| `sig` | `HybridSig`, 3373 | ([`parse.rs:53`](../../userland/nsh_roles/src/policy/parse.rs#L53 "HybridSig")) |

Each role ([`role.rs:56-72`](../../userland/nsh_roles/src/policy/role.rs#L56-L72 "role")):

| Field | Size | Rule |
|---|---|---|
| `name` | `bytes8(1..16)` | role name shape ([`role.rs:57-58`](../../userland/nsh_roles/src/policy/role.rs#L57-L58 "MAX_ROLE")) |
| `flags` | `u8` | bit 0: `record-commands: digest`; other bits zero ([`role.rs:29`](../../userland/nsh_roles/src/policy/role.rs#L29 "FLAG_DIGEST"), [`role.rs:60-61`](../../userland/nsh_roles/src/policy/role.rs#L60-L61 "FLAG_DIGEST")) |
| `approvals` | `u8` | 0 to 2: approvals an escalation needs ([`role.rs:63`](../../userland/nsh_roles/src/policy/role.rs#L63 "MAX_APPROVALS")) |
| `max_session_ms` | `u64` | 1 to 604 800 000 (7 days) ([`mod.rs:41`](../../userland/nsh_roles/src/policy/mod.rs#L41 "MAX_SPAN_MS"), [`role.rs:64`](../../userland/nsh_roles/src/policy/role.rs#L64 "MAX_SPAN_MS")) |
| `ceiling` | capability list | at least one name; known names only; no forbidden name ([`role.rs:65-68`](../../userland/nsh_roles/src/policy/role.rs#L65-L68 "ceiling")) |
| `escalation` | capability list | may be empty; known names only; no forbidden name ([`role.rs:69`](../../userland/nsh_roles/src/policy/role.rs#L69 "escalation")) |

- No key is both a role authority and an approver ([`keys.rs:46-48`](../../userland/nsh_roles/src/policy/keys.rs#L46-L48 "disjoint")).
- A role with `record-commands: digest` keeps a SHA-256 of each command in
  the record instead of its text ([nsh-v1-record-format.md](nsh-v1-record-format.md), [`api.rs:59-61`](../../userland/nsh_server/src/server/api.rs#L59-L61 "digest")).
- The signed bytes are every field before `sig`. The signature is over
  `SHA-512("nsh/1 policy\0" || signed bytes)`, both halves ([`parse.rs:52`](../../userland/nsh_roles/src/policy/parse.rs#L52 "signed"), [`verify.rs:53`](../../userland/nsh_roles/src/policy/verify.rs#L53 "Policy")).

The host accepts a table only when:

1. `signer` is the key id the host pins ([`verify.rs:49`](../../userland/nsh_roles/src/policy/verify.rs#L49 "anchor"));
2. `signer` is one of the role authorities of the table ([`verify.rs:52`](../../userland/nsh_roles/src/policy/verify.rs#L52 "authority"));
3. the signature verifies under that authority ([`verify.rs:53`](../../userland/nsh_roles/src/policy/verify.rs#L53 "verify"));
4. `serial` is at least the highest serial the host has installed. A table
   with a lower serial is refused, so an older table, signed before a key
   was dropped, cannot be replayed. The same serial may be reloaded ([`verify.rs:56-57`](../../userland/nsh_roles/src/policy/verify.rs#L56-L57 "min_serial")).

A table is refused whole. A host never runs on part of a table ([`error.rs:17-18`](../../userland/nsh_roles/src/error.rs#L17-L18 "refused")).

Implemented in: [`userland/nsh_roles/src/policy/parse.rs:41`](../../userland/nsh_roles/src/policy/parse.rs#L41 "parse"), [`userland/nsh_roles/src/policy/verify.rs:44`](../../userland/nsh_roles/src/policy/verify.rs#L44 "verify"), [`userland/nsh_roles/src/error.rs:32`](../../userland/nsh_roles/src/error.rs#L32 "PolicyError").

## nsh-revoke/1

The signed revocation list. It names revoked grants by `grant_id`, never
by hash, so one grant cannot be given a second hash that escapes the list ([`mod.rs:18-19`](../../userland/nsh_roles/src/revoke/mod.rs#L18-L19 "grant_id")).

| Field | Size | Rule |
|---|---|---|
| magic | 4 | `NSHV` ([`mod.rs:31`](../../userland/nsh_roles/src/revoke/mod.rs#L31 "REVOKE_MAGIC")) |
| version | `u16` | 1 ([`mod.rs:32`](../../userland/nsh_roles/src/revoke/mod.rs#L32 "REVOKE_VERSION")) |
| reserved | 2 | zero ([`parse.rs:42`](../../userland/nsh_roles/src/revoke/parse.rs#L42 "preamble")) |
| `fleet_id` | 16 | not all zeros; that of the table ([`parse.rs:43`](../../userland/nsh_roles/src/revoke/parse.rs#L43 "fleet"), [`verify.rs:35`](../../userland/nsh_roles/src/revoke/verify.rs#L35 "fleet_id")) |
| `issued_ms` | `u64` | |
| count | `u16` | 0 to 4096 ([`mod.rs:34`](../../userland/nsh_roles/src/revoke/mod.rs#L34 "MAX_REVOKED")) |
| grant ids | count × 16 | strictly ascending, none all zeros ([`parse.rs:51-57`](../../userland/nsh_roles/src/revoke/parse.rs#L51-L57 "chunks_exact")) |
| `signer` | 32 | key id of a role authority in the table ([`verify.rs:38`](../../userland/nsh_roles/src/revoke/verify.rs#L38 "authority")) |
| `sig` | `HybridSig`, 3373 | ([`parse.rs:62`](../../userland/nsh_roles/src/revoke/parse.rs#L62 "HybridSig")) |

- The signed bytes are every field before `sig`. The signature is over
  `SHA-512("nsh/1 revoke\0" || signed bytes)`, both halves ([`verify.rs:39`](../../userland/nsh_roles/src/revoke/verify.rs#L39 "Revoke")).
- The host accepts a list only when it is for the fleet of the table, its
  signer is one of the role authorities of the table, the signature verifies,
  and `issued_ms` is at least that of the newest list the host has
  accepted. The same list may be reloaded ([`verify.rs:35-44`](../../userland/nsh_roles/src/revoke/verify.rs#L35-L44 "fleet_id")).
- The list is **fresh** when `issued_ms <= now` and
  `now - issued_ms <= revocation_max_age_ms`. A list issued after `now`
  means the host clock is wrong, and is not fresh. A list that is not
  fresh refuses every login and every escalation ([`mod.rs:46-48`](../../userland/nsh_roles/src/revoke/mod.rs#L46-L48 "fresh"), [`host.rs:49-50`](../../userland/nsh_roles/src/check/host.rs#L49-L50 "fresh")).

Implemented in: [`userland/nsh_roles/src/revoke/parse.rs:40`](../../userland/nsh_roles/src/revoke/parse.rs#L40 "parse"), [`userland/nsh_roles/src/revoke/verify.rs:30`](../../userland/nsh_roles/src/revoke/verify.rs#L30 "verify"), [`userland/nsh_roles/src/check/host.rs:48`](../../userland/nsh_roles/src/check/host.rs#L48 "revocation").
