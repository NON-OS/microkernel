# nsh/1 keeping records on a host

Where a host writes the records and checkpoints of its sessions, and what
nsh.front keeps. The index is [nsh-v1-record.md](nsh-v1-record.md).

## Keeping records on a host

`userland/nsh_record_store` keeps each session record on a host that has a
filesystem ([`userland/nsh_record_store/src/lib.rs:17-29`](../../userland/nsh_record_store/src/lib.rs#L17-L29 "Store")). A `Keeper` follows the server events of one connection and writes,
into a directory the host owns (made `0700` if new, refused if not owner-only)
([`keeper.rs:46-54`](../../userland/nsh_record_store/src/keeper.rs#L46-L54 "keep"), [`store.rs:33-40`](../../userland/nsh_record_store/src/store.rs#L33-L40 "mode")):

| File | Holds |
|---|---|
| `<session id in hex>.record` | the bytes of every `Record` event, in order ([`store.rs:49-51`](../../userland/nsh_record_store/src/store.rs#L49-L51 "paths"), [`keeper.rs:58`](../../userland/nsh_record_store/src/keeper.rs#L58 "append_record")) |
| `<session id in hex>.ckpts` | every `nsh-ckpt/1`, end to end, 3465 bytes each ([`lib.rs:40`](../../userland/nsh_record_store/src/lib.rs#L40 "CKPT_LEN"), [`keeper.rs:85-93`](../../userland/nsh_record_store/src/keeper.rs#L85-L93 "ckpt")) |

- Both files are created new and owner-only (`0600`) ([`files.rs:60-61`](../../userland/nsh_record_store/src/files.rs#L60-L61 "create_new")). A second session with
  the same id is refused; nothing is written over ([`lib.rs:29`](../../userland/nsh_record_store/src/lib.rs#L29 "refused")).
- The header of the record comes before `Started` names the session, so it is held
  until then, never more than the largest header (`RECORD_HEADER_MAX`,
  16 KiB): a keeper handed more before `Started` fails ([`keeper.rs:61-66`](../../userland/nsh_record_store/src/keeper.rs#L61-L66 "RECORD_HEADER_MAX"), [`userland/nsh_server/src/record/header.rs:26`](../../userland/nsh_server/src/record/header.rs#L26 "HEADER_MAX")).
- Before a checkpoint is written, the record bytes it covers are synced ([`files.rs:49-51`](../../userland/nsh_record_store/src/files.rs#L49-L51 "sync_data")). A
  checkpoint therefore never names an entry a crash lost, and a record cut
  short checks as far as its last checkpoint. The checker takes one
  checkpoint per `--ckpt` file ([`userland/nsh_client/src/cli/args.rs:47`](../../userland/nsh_client/src/cli/args.rs#L47 "ckpt")), so split the `.ckpts` file into 3465-byte
  pieces first (`split -b 3465 -d ID.ckpts ID.ckpt.`).
- Both files are synced when the session closes ([`keeper.rs:51`](../../userland/nsh_record_store/src/keeper.rs#L51 "Closed")).
- A host whose keeper fails ends the connection, so no command runs
  unrecorded ([`keeper.rs:21-22`](../../userland/nsh_record_store/src/keeper.rs#L21-L22 "keeper")). `nshd` keeps records when `$NSHD_RECORDS` names a directory
  ([`nshd.rs:42-47`](../../userland/nsh_server_proofs/src/bin/nshd.rs#L42-L47 "NSHD_RECORDS")), with
  a checkpoint every 16 entries ([`serve.rs:36`](../../userland/nsh_server_proofs/src/kit/demo/serve.rs#L36 "CKPT_EVERY")).

**nsh.front keeps no record in this version.** It holds no filesystem
capability ([`Capsule.mk:19`](../../userland/capsule_nsh_front/Capsule.mk#L19 "CAPSULE_REQUIRED_CAPS"), without the `FileSystem` bit of [`src/capabilities/types/defs.rs:26`](../../src/capabilities/types/defs.rs#L26 "FileSystem")), so the record and checkpoints the server hands it are dropped
([`shell.rs:53-77`](../../userland/capsule_nsh_front/src/shell.rs#L53-L77 "match")),
and it writes no checkpoints (`ckpt_every: 0`) ([`session_start.rs:48`](../../userland/capsule_nsh_front/src/session_start.rs#L48 "ckpt_every")). The client still receives the
whole record, signed by the host keys, at the session end (`RECORD`), and
keeps it with `--records` ([`report_record.rs:42-49`](../../userland/nsh_client/src/connect/report_record.rs#L42-L49 "records")). A session cut short before its end leaves no
record anywhere. Keeping one in the guest needs a store nsh.front can write,
which changes its capability mask and so its measurement.

The record does not carry the attestation document, only its hash
([`header.rs:40`](../../userland/nsh_wire/src/record/header.rs#L40 "doc_hash")); the client keeps the
document beside its own copy (`--records`) ([`report_record.rs:49`](../../userland/nsh_client/src/connect/report_record.rs#L49 "doc")).

Implemented in: [`userland/nsh_record_store/src/keeper.rs:29`](../../userland/nsh_record_store/src/keeper.rs#L29 "Keeper").
