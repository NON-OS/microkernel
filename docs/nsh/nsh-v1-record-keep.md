# nsh/1 keeping records on a host

Where a host writes the records and checkpoints of its sessions, and what
nsh.front keeps. The index is [nsh-v1-record.md](nsh-v1-record.md).

## Keeping records on a host

`userland/nsh_record_store` keeps the record of each session on a host that has a
filesystem. A `Keeper` follows one connection server events and writes,
into a directory the host owns (made `0700` if new):

| File | Holds |
|---|---|
| `<session id in hex>.record` | the bytes of every `Record` event, in order |
| `<session id in hex>.ckpts` | every `nsh-ckpt/1`, end to end, 3465 bytes each |

- Both files are created new and owner-only (`0600`). A second session with
  the same id is refused; nothing is written over.
- The header of the record comes before `Started` names the session, so it is held
  until then, never more than the largest header (`RECORD_HEADER_MAX`,
  16 KiB): a keeper handed more before `Started` fails.
- Before a checkpoint is written, the record bytes it covers are synced. A
  checkpoint therefore never names an entry a crash lost, and a record cut
  short checks as far as its last checkpoint. The checker takes one
  checkpoint per `--ckpt` file, so split the `.ckpts` file into 3465-byte
  pieces first (`split -b 3465 -d ID.ckpts ID.ckpt.`).
- Both files are synced when the session closes.
- A host whose keeper fails ends the connection, so no command runs
  unrecorded. `nshd` keeps records when `$NSHD_RECORDS` names a directory, with
  a checkpoint every 16 entries.

**nsh.front keeps no record in this version.** It holds no filesystem
capability, so the record and checkpoints the server hands it are dropped,
and it writes no checkpoints (`ckpt_every: 0`). The client still receives the
whole record, signed by the host keys, at the end of the session (`RECORD`), and
keeps it with `--records`. A session cut short before its end leaves no
record anywhere. Keeping one in the guest needs a store nsh.front can write,
which changes its capability mask and so its measurement.

The record does not carry the attestation document; the client keeps the
document beside its own copy (`--records`).

Implemented in: `userland/nsh_record_store`.
