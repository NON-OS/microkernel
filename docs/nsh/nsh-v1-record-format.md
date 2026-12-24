# nsh/1 record format

The bytes of a session record: its header and its entries. `BOX` entries
and the footer are in [nsh-v1-record-footer.md](nsh-v1-record-footer.md).
All integers are little-endian. The index is [nsh-v1-record.md](nsh-v1-record.md).

## nsh-record/1

A record is a header, zero or more entries, and a footer
([`userland/nsh_wire/src/record/parse.rs:38-63`](../../userland/nsh_wire/src/record/parse.rs#L38-L63 "parse")).

| Limit | Value |
|---|---|
| Record size | at most 64 MiB (67 108 864 bytes) ([`header.rs:28`](../../userland/nsh_wire/src/record/header.rs#L28 "MAX_RECORD")) |
| Entries | at most 2^20 (1 048 576) ([`header.rs:29`](../../userland/nsh_wire/src/record/header.rs#L29 "MAX_RECORD_ENTRIES"), [`parse.rs:51`](../../userland/nsh_wire/src/record/parse.rs#L51 "MAX_RECORD_ENTRIES")) |

### Header

The fields in order, as [`header_read.rs:28-45`](../../userland/nsh_wire/src/record/header_read.rs#L28-L45 "read")
reads them and [`userland/nsh_server/src/record/start.rs:30-47`](../../userland/nsh_server/src/record/start.rs#L30-L47 "start")
writes them.

| Field | Size | Rule |
|---|---|---|
| magic | 4 | `NSHR` ([`header.rs:25`](../../userland/nsh_wire/src/record/header.rs#L25 "RECORD_MAGIC")) |
| version | `u16` | 1 ([`header.rs:26`](../../userland/nsh_wire/src/record/header.rs#L26 "RECORD_VERSION")) |
| reserved | 2 | zero ([`reader.rs:54`](../../userland/nsh_wire/src/reader.rs#L54 "preamble")) |
| `session_id` | 16 | the id `AUTH_OK` gave ([`auth_ok.rs:23`](../../userland/nsh_wire/src/auth_ok.rs#L23 "SESSION_ID_LEN")) |
| `start_ms` | `u64` | |
| `transcript` | 64 | `TH(SERVER_HELLO)` of the session handshake ([`header.rs:35-37`](../../userland/nsh_wire/src/record/header.rs#L35-L37 "TH")) |
| `host` | `HybridPublic`, 1984 | the host keys ([`keys.rs:27`](../../userland/nsh_wire/src/keys.rs#L27 "HYBRID_PUBLIC_LEN")) |
| `enrol` | `bytes16(1..4205)` | the `nsh-enrol/1` certificate `HOST_PROOF` carried ([`host_proof.rs:27-28`](../../userland/nsh_wire/src/host_proof.rs#L27-L28 "MAX_ENROL")) |
| `doc_hash` | 64 | SHA-512 of the attestation document `HOST_PROOF` carried ([`proof.rs:56`](../../userland/nsh_server/src/server/proof.rs#L56 "doc_hash")) |
| `subject` | 64 | key digest of the user key ([`hybrid.rs:36`](../../userland/nsh_roles/src/hybrid.rs#L36 "key_digest")) |
| `user` | `bytes8(1..32)` | user name shape ([`names.rs:23`](../../userland/nsh_wire/src/names.rs#L23 "MAX_USER")) |
| `role` | `bytes8(1..16)` | role name shape ([`names.rs:24`](../../userland/nsh_wire/src/names.rs#L24 "MAX_ROLE")) |
| `grant_hash` | 64 | `H(grant)` of the base grant ([nsh-v1-roles-formats.md](nsh-v1-roles-formats.md), [`session.rs:31`](../../userland/nsh_roles/src/session.rs#L31 "grant_hash")) |
| `caps` | capability list | 1 to 64 names: what the session was given ([`header_read.rs:43-45`](../../userland/nsh_wire/src/record/header_read.rs#L43-L45 "is_empty"), [`cap_names.rs:30`](../../userland/nsh_wire/src/cap_names.rs#L30 "MAX_CAPS")) |

From `transcript` and `host`, a checker recomputes the challenge the
attestation document must carry ([`header.rs:35-37`](../../userland/nsh_wire/src/record/header.rs#L35-L37 "TH")).

Implemented in: [`userland/nsh_wire/src/record/header.rs:32`](../../userland/nsh_wire/src/record/header.rs#L32 "RecordHeader"), [`userland/nsh_wire/src/record/header_read.rs:28`](../../userland/nsh_wire/src/record/header_read.rs#L28 "read").

### Entries

| Field | Size | Rule |
|---|---|---|
| `seq` | `u32` | 0 for the first entry, then counting up by one, without a gap ([`parse.rs:48`](../../userland/nsh_wire/src/record/parse.rs#L48 "seq")) |
| `at_ms` | `u64` | not before that of the previous entry, nor before `start_ms` ([`parse.rs:45-48`](../../userland/nsh_wire/src/record/parse.rs#L45-L48 "start_ms")) |
| `kind` | `u8` | 1 to 9 ([`body.rs:30-63`](../../userland/nsh_wire/src/record/body.rs#L30-L63 "kind")) |
| `body` | `bytes16(1..4096)` | read exactly, by kind ([`entry.rs:72`](../../userland/nsh_wire/src/record/entry.rs#L72 "MAX_COMMAND"), [`body.rs:65`](../../userland/nsh_wire/src/record/body.rs#L65 "finish")) |

| Kind | Name | Body |
|---|---|---|
| 1 | `COMMAND` | the command line: 1 to 4096 bytes ([`body.rs:31`](../../userland/nsh_wire/src/record/body.rs#L31 "Command")) |
| 2 | `OUTPUT` | `bytes: u64`, `digest: 32` ([`body.rs:32`](../../userland/nsh_wire/src/record/body.rs#L32 "Output")) |
| 3 | `REFUSED_CALL` | `tag: u32`, `cap: bytes8(1..32)` (capability name shape) ([`body.rs:34-38`](../../userland/nsh_wire/src/record/body.rs#L34-L38 "tag")) |
| 4 | `ESC_GRANTED` | `grant: 64`, `expires_ms: u64`, `caps`: capability list of 1 to 64 names ([`body.rs:40-46`](../../userland/nsh_wire/src/record/body.rs#L40-L46 "expires_ms")) |
| 5 | `ESC_REFUSED` | `reason: u16` (16 to 24, 32 to 35), `grant: 64` ([`body.rs:48-52`](../../userland/nsh_wire/src/record/body.rs#L48-L52 "refuses_escalation"), [`reason_sets.rs:46-47`](../../userland/nsh_wire/src/reason_sets.rs#L46-L47 "refuses_escalation")) |
| 6 | `ESC_ENDED` | `grant: 64`, `why: u8` (1 to 3) ([`body.rs:54-59`](../../userland/nsh_wire/src/record/body.rs#L54-L59 "grant")) |
| 7 | `EXIT` | `status: i32` ([`body.rs:60`](../../userland/nsh_wire/src/record/body.rs#L60 "Exit")) |
| 8 | `COMMAND_DIGEST` | 32: SHA-256 of the command line ([`body.rs:61`](../../userland/nsh_wire/src/record/body.rs#L61 "CommandDigest"), [`api.rs:61`](../../userland/nsh_server/src/server/api.rs#L61 "sha256")) |
| 9 | `BOX` | 110 bytes ([nsh-v1-record-footer.md](nsh-v1-record-footer.md), [`userland/nsh_wire/src/record/boxed.rs:33`](../../userland/nsh_wire/src/record/boxed.rs#L33 "BOX_BODY")) |

- A kind outside 1 to 9 is refused. So is a reason, a `why` or a flag out
  of its range ([`body.rs:51-63`](../../userland/nsh_wire/src/record/body.rs#L51-L63 "Value")).
- A role with `record-commands: digest` keeps `COMMAND_DIGEST` entries in
  place of command text ([`api.rs:59-61`](../../userland/nsh_server/src/server/api.rs#L59-L61 "digest")).
- In `ESC_GRANTED`, `ESC_REFUSED` and `ESC_ENDED`, `grant` is the
  hash of the escalation grant, `H(grant)` ([`escalate.rs:33`](../../userland/nsh_server/src/server/escalate.rs#L33 "grant_hash")).

- `OUTPUT` covers one run of terminal output: every byte the host sent in
  `OUTPUT` frames since the entry before it. `bytes` counts them and
  `digest` is their SHA-256. The host writes the run before any entry of
  another kind and before the session ends, so every byte sent is counted
  once ([`output.rs:36-61`](../../userland/nsh_server/src/record/output.rs#L36-L61 "output"), [`log.rs:36`](../../userland/nsh_server/src/server/log.rs#L36 "flush")).

- `REFUSED_CALL` names a call the kernel refused the session capsule: `tag`
  is the kernel identifier for the syscall, as its refused-call report
  gives it, and `cap` the capability the capsule lacked ([`api_calls.rs:29-42`](../../userland/nsh_server/src/server/api_calls.rs#L29-L42 "refused_call")).
- `COMMAND` holds a command line as the shell ran it, 1 to 4096 bytes. A
  role whose flags keep digests, and any line over 4096 bytes, is written
  as `COMMAND_DIGEST`, the SHA-256 of the line, instead ([`api.rs:53-64`](../../userland/nsh_server/src/server/api.rs#L53-L64 "command")).

- the `why` of `ESC_ENDED`: 1, the window of the escalation grant closed; 2, the
  session it belonged to ended first; 3, the escalation grant or its base
  grant was revoked ([`end_reason.rs:40-46`](../../userland/nsh_server/src/end_reason.rs#L40-L46 "EscEnd")). When a session ends with an escalation running, its
  `ESC_ENDED` (why 2) comes before `EXIT` ([`exit.rs:38-40`](../../userland/nsh_server/src/server/exit.rs#L38-L40 "SessionEnded")).

Implemented in: [`userland/nsh_wire/src/record/entry.rs:67`](../../userland/nsh_wire/src/record/entry.rs#L67 "read"), [`userland/nsh_wire/src/record/body.rs:28`](../../userland/nsh_wire/src/record/body.rs#L28 "parse").
