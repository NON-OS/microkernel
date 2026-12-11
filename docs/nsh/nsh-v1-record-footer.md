# nsh/1 record BOX entries and footer

The `BOX` entry and the footer that closes a session record. The header
and the other entries are in [nsh-v1-record-format.md](nsh-v1-record-format.md); the index is [nsh-v1-record.md](nsh-v1-record.md).
All integers are little-endian.

## BOX entries

A `BOX` entry records the run of one Linux program in a box, as `capsule_linux`
enforced it. It carries BOX REPORT v1 field for field, without the
examples. Its body is exactly 110 bytes:

| Field | Size | Rule |
|---|---|---|
| `preset` | `u8` | 0 strict, 1 offline, 2 allow |
| `policy` | 32 | BLAKE3 hash of the policy of the box |
| `started` | `u8` | 0 or 1 |
| `exit` | `i32` | |
| `counts` | 9 × `u64` | refusals by kind, in this order: `write`, `network`, `exec`, `jit`, `display`, `models`, `call`, `barred`, `unserved` |

The total refusals of the run are the sum of the counts, held at `u64::MAX`.

Kind 9 is provisional. While it is, a host does not sign a record that
holds a `BOX` entry. A checker reads it and reports that the record holds one: a
complete record holding a `BOX` entry is not reported as plainly complete.

Implemented in: `userland/nsh_wire/src/record/boxed.rs`, `userland/nsh_client/src/record/verdict.rs`, `userland/nsh_client/src/cli/out.rs`.

## Footer

The footer is the last 3450 bytes. Entries are read while more than that
remains.

| Field | Size | Rule |
|---|---|---|
| `count` | `u32` | the number of entries |
| `end_ms` | `u64` | not before the `at_ms` of the last entry, nor before `start_ms` |
| `end_reason` | `u8` | 1 to 6 |
| `chain` | 64 | the chain after the last entry |
| `sig` | `HybridSig`, 3373 | |

The host keys sign:

```
SHA-512("nsh/1 record-sig\0" || SHA-512(every record byte before sig))
```

Both halves must verify under the `host` of the header.

`end_reason`:

| Code | The session ended because |
|---|---|
| 1 | the client sent `CLOSE` |
| 2 | the shell exited on its own |
| 3 | no input arrived within `AUTH_OK` `idle_s` |
| 4 | the grant ran out, or the longest session of the role was reached |
| 5 | it was aborted: a broken frame, a spent direction, or the client `ABORT` |
| 6 | the host ended it: the grant was revoked, the record reached the host cap, or the host could not keep the session |

A host holds each record to a cap of its choosing, from 64 KiB to 64 MiB.
It keeps room back for the entries a session ends with (`OUTPUT`,
`ESC_ENDED`, `EXIT`) and the footer, so a record at its cap still ends and
is signed (end reason 6).

Implemented in: `userland/nsh_server/src/end_reason.rs`, `userland/nsh_server/src/record/`.

Implemented in: `userland/nsh_wire/src/record/footer.rs`, `userland/nsh_wire/src/record/parse.rs`, `userland/nsh_client/src/record/verify.rs`.
