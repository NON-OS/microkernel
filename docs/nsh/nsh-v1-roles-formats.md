# nsh/1 grants, role table and revocation list

The grant of the user, the host role table and the revocation list. Times are
`u64` milliseconds of the clock of the host itself; integers are little-endian.
The index is [nsh-v1-roles.md](nsh-v1-roles.md).

## nsh-grant/1

A grant names the role of a user for a while. A base grant opens a session. An
escalation grant names more capabilities, for at most one hour, under a
base grant, and may carry approvals from others.

| Field | Size | Rule |
|---|---|---|
| magic | 4 | `NSHG` |
| version | `u16` | 1 |
| kind | `u8` | 1 base, 2 escalation |
| reserved | `u8` | 0 |
| `grant_id` | 16 | not all zeros |
| `parent_id` | 16 | base: all zeros; escalation: not all zeros and not `grant_id` |
| `fleet_id` | 16 | not all zeros |
| `subject` | 64 | key digest of the `HybridPublic` of the user |
| `user` | `bytes8(1..32)` | user name shape |
| `role` | `bytes8(1..16)` | role name shape |
| `caps` | capability list | 1 to 64 names, ascending |
| `not_before_ms` | `u64` | less than `not_after_ms` |
| `not_after_ms` | `u64` | |
| `issuer` | 32 | key id of a role authority |
| `sig` | `HybridSig`, 3373 | |
| approval count | `u8` | 0 to 2; 0 for a base grant |
| approvals | count × 3405 | each `approver: 32` (key id), `sig: HybridSig` |

- **Signed bytes:** every field from `magic` up to and including `issuer`.
- **Issuer signature:** `SHA-512("nsh/1 grant\0" || signed bytes)`, both
  halves, by the role authority `issuer` names.
- **Approval signature:** `SHA-512("nsh/1 approve\0" || SHA-512("nsh/1 grant\0" || signed bytes))`,
  both halves, by the approver.
- **`H(grant)`:** SHA-512 of the signed bytes and `sig`. Approvals are left
  out, since the issuer did not sign them.
- An approval comes from someone other than the issuer. Two approvals name
  two approvers in strictly ascending key id order, so one set of
  approvals has one encoding.
- The largest grant is 12 516 bytes.

Implemented in: `userland/nsh_wire/src/grant/types.rs`, `userland/nsh_wire/src/grant/parse.rs`, `userland/nsh_wire/src/grant/rules.rs`, `userland/nsh_wire/src/grant/approval.rs`, `userland/nsh_roles/src/session.rs`.

## nsh-policy/1

The host role table. It is trusted only once its signature verifies
under the key id the host pins.

| Field | Size | Rule |
|---|---|---|
| magic | 4 | `NSHP` |
| version | `u16` | 1 |
| reserved | 2 | zero |
| `fleet_id` | 16 | not all zeros |
| `serial` | `u64` | |
| `issued_ms` | `u64` | |
| `revocation_max_age_ms` | `u64` | 1 to 86 400 000 (24 h) |
| role authorities | `u8` count (1 to 8), then that many `HybridPublic` | strictly ascending by key id |
| approvers | `u8` count (0 to 16), then that many `HybridPublic` | strictly ascending by key id |
| roles | `u8` count (1 to 16), then each role | strictly ascending by name |
| `signer` | 32 | key id |
| `sig` | `HybridSig`, 3373 | |

Each role:

| Field | Size | Rule |
|---|---|---|
| `name` | `bytes8(1..16)` | role name shape |
| `flags` | `u8` | bit 0: `record-commands: digest`; other bits zero |
| `approvals` | `u8` | 0 to 2: approvals an escalation needs |
| `max_session_ms` | `u64` | 1 to 604 800 000 (7 days) |
| `ceiling` | capability list | at least one name; known names only; no forbidden name |
| `escalation` | capability list | may be empty; known names only; no forbidden name |

- No key is both a role authority and an approver.
- A role with `record-commands: digest` keeps a SHA-256 of each command in
  the record instead of its text ([nsh-v1-record-format.md](nsh-v1-record-format.md)).
- The signed bytes are every field before `sig`. The signature is over
  `SHA-512("nsh/1 policy\0" || signed bytes)`, both halves.

The host accepts a table only when:

1. `signer` is the key id the host pins;
2. `signer` is one of the role authorities of the table;
3. the signature verifies under that authority;
4. `serial` is at least the highest serial the host has installed. A table
   with a lower serial is refused, so an older table, signed before a key
   was dropped, cannot be replayed. The same serial may be reloaded.

A table is refused whole. A host never runs on part of a table.

Implemented in: `userland/nsh_roles/src/policy/`, `userland/nsh_roles/src/error.rs`.

## nsh-revoke/1

The signed revocation list. It names revoked grants by `grant_id`, never
by hash, so one grant cannot be given a second hash that escapes the list.

| Field | Size | Rule |
|---|---|---|
| magic | 4 | `NSHV` |
| version | `u16` | 1 |
| reserved | 2 | zero |
| `fleet_id` | 16 | not all zeros; that of the table |
| `issued_ms` | `u64` | |
| count | `u16` | 0 to 4096 |
| grant ids | count × 16 | strictly ascending, none all zeros |
| `signer` | 32 | key id of a role authority in the table |
| `sig` | `HybridSig`, 3373 | |

- The signed bytes are every field before `sig`. The signature is over
  `SHA-512("nsh/1 revoke\0" || signed bytes)`, both halves.
- The host accepts a list only when it is for the fleet of the table, its
  signer is one of the role authorities of the table, the signature verifies,
  and `issued_ms` is at least that of the newest list the host has
  accepted. The same list may be reloaded.
- The list is **fresh** when `issued_ms <= now` and
  `now - issued_ms <= revocation_max_age_ms`. A list issued after `now`
  means the host clock is wrong, and is not fresh. A list that is not
  fresh refuses every login and every escalation.

Implemented in: `userland/nsh_roles/src/revoke/`, `userland/nsh_roles/src/check/host.rs`.
