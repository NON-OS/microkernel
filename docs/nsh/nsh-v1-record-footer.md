# nsh/1 record BOX entries and footer

The `BOX` entry and the footer that closes a session record. The header
and the other entries are in [nsh-v1-record-format.md](nsh-v1-record-format.md); the index is [nsh-v1-record.md](nsh-v1-record.md).
All integers are little-endian.

## BOX entries

A `BOX` entry records the run of one Linux program in a box, as `capsule_linux`
enforced it. It carries BOX REPORT v2 field for field, without the
examples ([`userland/nsh_wire/src/record/boxed.rs:17-22`](../../userland/nsh_wire/src/record/boxed.rs#L17-L22 "BOX")). Its body is exactly 118 bytes, or 110 for an entry of
BOX REPORT v1, whose nine counts stop before `memory`; such an entry reads with
no memory refusal ([`boxed.rs:32-34`](../../userland/nsh_wire/src/record/boxed.rs#L32-L34 "BOX_BODY"), [`boxed.rs:68-73`](../../userland/nsh_wire/src/record/boxed.rs#L68-L73 "v1")):

| Field | Size | Rule |
|---|---|---|
| `preset` | `u8` | 0 strict, 1 offline, 2 allow ([`boxed.rs:55-60`](../../userland/nsh_wire/src/record/boxed.rs#L55-L60 "preset")) |
| `policy` | 32 | BLAKE3 hash of the policy of the box ([`boxed.rs:46-47`](../../userland/nsh_wire/src/record/boxed.rs#L46-L47 "BLAKE3")) |
| `started` | `u8` | 0 or 1 ([`boxed.rs:62-66`](../../userland/nsh_wire/src/record/boxed.rs#L62-L66 "started")) |
| `exit` | `i32` | ([`boxed.rs:67`](../../userland/nsh_wire/src/record/boxed.rs#L67 "exit")) |
| `counts` | 10 × `u64` | refusals by kind, in this order: `write`, `network`, `exec`, `jit`, `display`, `models`, `call`, `barred`, `unserved`, `memory` ([`boxed.rs:28-30`](../../userland/nsh_wire/src/record/boxed.rs#L28-L30 "BOX_KINDS")) |

The total refusals of the run are the sum of the counts, held at `u64::MAX`
([`boxed.rs:77-79`](../../userland/nsh_wire/src/record/boxed.rs#L77-L79 "refused")).

Kind 9 is provisional. While it is, a host does not sign a record that
holds a `BOX` entry: the entry kinds the host writes stop at 8
([`userland/nsh_server/src/record/kind.rs:20-29`](../../userland/nsh_server/src/record/kind.rs#L20-L29 "Kind")). A checker reads it and reports that the record holds one: a
complete record holding a `BOX` entry is not reported as plainly complete
([`verdict.rs:32-34`](../../userland/nsh_client/src/record/verdict.rs#L32-L34 "BOX"), [`out.rs:46-50`](../../userland/nsh_client/src/cli/out.rs#L46-L50 "boxed")).

Implemented in: [`userland/nsh_wire/src/record/boxed.rs:50`](../../userland/nsh_wire/src/record/boxed.rs#L50 "read"), [`userland/nsh_client/src/record/verdict.rs:25`](../../userland/nsh_client/src/record/verdict.rs#L25 "Verdict"), [`userland/nsh_client/src/cli/out.rs:42`](../../userland/nsh_client/src/cli/out.rs#L42 "verdict").

## Footer

The footer is the last 3450 bytes ([`footer.rs:23`](../../userland/nsh_wire/src/record/footer.rs#L23 "FOOTER_LEN")). Entries are read while more than that
remains ([`parse.rs:46`](../../userland/nsh_wire/src/record/parse.rs#L46 "FOOTER_LEN")).

| Field | Size | Rule |
|---|---|---|
| `count` | `u32` | the number of entries ([`parse.rs:59`](../../userland/nsh_wire/src/record/parse.rs#L59 "count")) |
| `end_ms` | `u64` | not before the `at_ms` of the last entry, nor before `start_ms` ([`parse.rs:45`](../../userland/nsh_wire/src/record/parse.rs#L45 "start_ms"), [`parse.rs:59`](../../userland/nsh_wire/src/record/parse.rs#L59 "end_ms")) |
| `end_reason` | `u8` | 1 to 6 ([`footer.rs:39`](../../userland/nsh_wire/src/record/footer.rs#L39 "end_reason")) |
| `chain` | 64 | the chain after the last entry ([`verify.rs:55`](../../userland/nsh_client/src/record/verify.rs#L55 "chain")) |
| `sig` | `HybridSig`, 3373 | ([`keys.rs:28`](../../userland/nsh_wire/src/keys.rs#L28 "HYBRID_SIG_LEN")) |

The host keys sign
([`userland/nsh_server/src/record/footer.rs:39`](../../userland/nsh_server/src/record/footer.rs#L39 "RecordSig"), [`labels.rs:43`](../../userland/nsh_crypto/src/labels.rs#L43 "RecordSig"), [`labels.rs:55-59`](../../userland/nsh_crypto/src/labels.rs#L55-L59 "labelled")):

```
SHA-512("nsh/1 record-sig\0" || SHA-512(every record byte before sig))
```

Both halves must verify under the `host` of the header
([`verify.rs:58-59`](../../userland/nsh_client/src/record/verify.rs#L58-L59 "digest")).

`end_reason` ([`userland/nsh_server/src/end_reason.rs:22-37`](../../userland/nsh_server/src/end_reason.rs#L22-L37 "EndReason")):

| Code | The session ended because |
|---|---|
| 1 | the client sent `CLOSE` |
| 2 | the shell exited on its own |
| 3 | no input arrived within `AUTH_OK` `idle_s` |
| 4 | the grant ran out, or the longest session of the role was reached |
| 5 | it was aborted: a broken frame, a spent direction, or the client `ABORT` |
| 6 | the host ended it: the grant was revoked, the record reached the host cap, or the host could not keep the session |

A host holds each record to a cap of its choosing, from 64 KiB to 64 MiB
([`config.rs:25`](../../userland/nsh_server/src/config.rs#L25 "MIN_RECORD"), [`config.rs:48`](../../userland/nsh_server/src/config.rs#L48 "MIN_RECORD")).
It keeps room back for the entries a session ends with (`OUTPUT`,
`ESC_ENDED`, `EXIT`) and the footer, so a record at its cap still ends and
is signed (end reason 6) ([`record/mod.rs:45`](../../userland/nsh_server/src/record/mod.rs#L45 "CLOSING_ROOM"), [`log_ckpt.rs:51`](../../userland/nsh_server/src/server/log_ckpt.rs#L51 "Host")).

Implemented in: [`userland/nsh_server/src/end_reason.rs:22`](../../userland/nsh_server/src/end_reason.rs#L22 "EndReason"), [`userland/nsh_server/src/record/footer.rs:31`](../../userland/nsh_server/src/record/footer.rs#L31 "close").

Implemented in: [`userland/nsh_wire/src/record/footer.rs:35`](../../userland/nsh_wire/src/record/footer.rs#L35 "read"), [`userland/nsh_wire/src/record/parse.rs:38`](../../userland/nsh_wire/src/record/parse.rs#L38 "parse"), [`userland/nsh_client/src/record/verify.rs:35`](../../userland/nsh_client/src/record/verify.rs#L35 "verify_record").
