# nsh/1 record chain and checkpoints

How the entries of a record are chained, and the `nsh-ckpt/1` checkpoint that
signs the chain part way. The index is [nsh-v1-record.md](nsh-v1-record.md). All integers are little-endian.

## The chain

```
c(0)   = SHA-512("nsh/1 record\0" || header bytes)
c(n+1) = SHA-512(c(n) || entry n bytes)
```

The client recomputes it in [`userland/nsh_client/src/record/walk.rs:40`](../../userland/nsh_client/src/record/walk.rs#L40 "walk"), the host in
[`userland/nsh_server/src/record/entry.rs:61`](../../userland/nsh_server/src/record/entry.rs#L61 "link").

- The header bytes are the whole header, from `magic` to the end of `caps`
  ([`userland/nsh_client/src/record/walk.rs:46`](../../userland/nsh_client/src/record/walk.rs#L46 "header"), [`userland/nsh_wire/src/record/header_read.rs:42`](../../userland/nsh_wire/src/record/header_read.rs#L42 "caps")).
- The bytes of an entry are the whole entry: `seq`, `at_ms`, `kind`, the
  length field of the body and the body ([`userland/nsh_wire/src/record/entry.rs:73`](../../userland/nsh_wire/src/record/entry.rs#L73 "bytes")).
- The `chain` of the footer is `c(count)` ([`userland/nsh_wire/src/record/footer.rs:30`](../../userland/nsh_wire/src/record/footer.rs#L30 "chain")).

## nsh-ckpt/1

A checkpoint is the signature of the host keys over the chain after one entry
([`userland/nsh_client/src/record/ckpt.rs:38`](../../userland/nsh_client/src/record/ckpt.rs#L38 "check")).
It lets a record that has no footer, as a crash leaves it, be checked as
far as the checkpoint ([`userland/nsh_client/src/record/walk.rs:55`](../../userland/nsh_client/src/record/walk.rs#L55 "Chain")).

| Field | Size | Rule |
|---|---|---|
| magic | 4 | `NSHC` ([`userland/nsh_client/src/record/ckpt.rs:54`](../../userland/nsh_client/src/record/ckpt.rs#L54 "preamble"), [`userland/nsh_server/src/record/ckpt.rs:28`](../../userland/nsh_server/src/record/ckpt.rs#L28 "CKPT_MAGIC")) |
| version | `u16` | 1 |
| reserved | 2 | zero |
| `session_id` | 16 | that of the record ([`userland/nsh_client/src/record/ckpt.rs:43`](../../userland/nsh_client/src/record/ckpt.rs#L43 "Session")) |
| `seq` | `u32` | the last entry it covers |
| `chain` | 64 | `c(seq + 1)`: the chain after entry `seq` |
| `sig` | `HybridSig`, 3373 | |

A checkpoint is 3465 bytes ([`userland/nsh_client/src/record/ckpt.rs:29`](../../userland/nsh_client/src/record/ckpt.rs#L29 "CKPT_LEN")). The host keys sign
([`userland/nsh_client/src/record/ckpt.rs:46`](../../userland/nsh_client/src/record/ckpt.rs#L46 "RecordCkpt"), [`userland/nsh_crypto/src/labels.rs:44`](../../userland/nsh_crypto/src/labels.rs#L44 "RecordCkpt")):

```
SHA-512("nsh/1 record-ckpt\0" || SHA-512(every checkpoint byte before sig))
```

Checkpoints are kept beside the record, not inside it
([`userland/nsh_record_store/src/files.rs:32`](../../userland/nsh_record_store/src/files.rs#L32 "ckpts")).

A host writes a checkpoint after every `ckpt_every` entries, a number it
chooses (0 writes none, [`userland/nsh_server/src/record/entry.rs:65`](../../userland/nsh_server/src/record/entry.rs#L65 "ckpt_every")), and keeps each beside the record as the record
grows ([`userland/nsh_record_store/src/keeper.rs:93`](../../userland/nsh_record_store/src/keeper.rs#L93 "append_ckpt")). A record cut short by a crash is then checked as far as its last
checkpoint ([`userland/nsh_client/src/record/cut.rs:42`](../../userland/nsh_client/src/record/cut.rs#L42 "walk")).
