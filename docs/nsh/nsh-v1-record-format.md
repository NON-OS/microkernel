# nsh/1 record format

The bytes of a session record: its header and its entries. `BOX` entries
and the footer are in [nsh-v1-record-footer.md](nsh-v1-record-footer.md).
All integers are little-endian. The index is [nsh-v1-record.md](nsh-v1-record.md).

## nsh-record/1

A record is a header, zero or more entries, and a footer.

| Limit | Value |
|---|---|
| Record size | at most 64 MiB (67 108 864 bytes) |
| Entries | at most 2^20 (1 048 576) |

### Header

| Field | Size | Rule |
|---|---|---|
| magic | 4 | `NSHR` |
| version | `u16` | 1 |
| reserved | 2 | zero |
| `session_id` | 16 | the id `AUTH_OK` gave |
| `start_ms` | `u64` | |
| `transcript` | 64 | `TH(SERVER_HELLO)` of the handshake of the session |
| `host` | `HybridPublic`, 1984 | the host keys |
| `enrol` | `bytes16(1..4205)` | the `nsh-enrol/1` certificate `HOST_PROOF` carried |
| `doc_hash` | 64 | SHA-512 of the attestation document `HOST_PROOF` carried |
| `subject` | 64 | key digest of the user key |
| `user` | `bytes8(1..32)` | user name shape |
| `role` | `bytes8(1..16)` | role name shape |
| `grant_hash` | 64 | `H(grant)` of the base grant ([nsh-v1-roles-formats.md](nsh-v1-roles-formats.md)) |
| `caps` | capability list | 1 to 64 names: what the session was given |

From `transcript` and `host`, a checker recomputes the challenge the
attestation document must carry.

Implemented in: `userland/nsh_wire/src/record/header.rs`, `userland/nsh_wire/src/record/header_read.rs`.

### Entries

| Field | Size | Rule |
|---|---|---|
| `seq` | `u32` | 0 for the first entry, then counting up by one, without a gap |
| `at_ms` | `u64` | not before those of the previous entry, nor before `start_ms` |
| `kind` | `u8` | 1 to 9 |
| `body` | `bytes16(1..4096)` | read exactly, by kind |

| Kind | Name | Body |
|---|---|---|
| 1 | `COMMAND` | the command line: 1 to 4096 bytes |
| 2 | `OUTPUT` | `bytes: u64`, `digest: 32` |
| 3 | `REFUSED_CALL` | `tag: u32`, `cap: bytes8(1..32)` (capability name shape) |
| 4 | `ESC_GRANTED` | `grant: 64`, `expires_ms: u64`, `caps`: capability list of 1 to 64 names |
| 5 | `ESC_REFUSED` | `reason: u16` (16 to 24, 32 to 35), `grant: 64` |
| 6 | `ESC_ENDED` | `grant: 64`, `why: u8` (1 to 3) |
| 7 | `EXIT` | `status: i32` |
| 8 | `COMMAND_DIGEST` | 32: SHA-256 of the command line |
| 9 | `BOX` | 110 bytes ([nsh-v1-record-footer.md](nsh-v1-record-footer.md)) |

- A kind outside 1 to 9 is refused. So is a reason, a `why` or a flag out
  of its range.
- A role with `record-commands: digest` keeps `COMMAND_DIGEST` entries in
  place of command text.
- In `ESC_GRANTED`, `ESC_REFUSED` and `ESC_ENDED`, `grant` is the
  the hash of escalation grant, `H(grant)`.

- `OUTPUT` covers one run of terminal output: every byte the host sent in
  `OUTPUT` frames since the entry before it. `bytes` counts them and
  `digest` is their SHA-256. The host writes the run before any entry of
  another kind and before the session ends, so every byte sent is counted
  once.

- `REFUSED_CALL` names a call the kernel refused the session capsule: `tag`
  is the identifier of the kernel for the syscall, as its refused-call report
  gives it, and `cap` the capability the capsule lacked.
- `COMMAND` holds a command line as the shell ran it, 1 to 4096 bytes. A
  role whose flags keep digests, and any line over 4096 bytes, is written
  as `COMMAND_DIGEST`, the SHA-256 of the line, instead.

- `ESC_ENDED` `why`: 1, the window of the escalation grant closed; 2, the
  session it belonged to ended first; 3, the escalation grant or its base
  grant was revoked. When a session ends with an escalation running, its
  `ESC_ENDED` (why 2) comes before `EXIT`.

Implemented in: `userland/nsh_wire/src/record/entry.rs`, `userland/nsh_wire/src/record/body.rs`.
