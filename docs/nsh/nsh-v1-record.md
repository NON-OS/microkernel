# nsh/1 session record

The host keeps a record of every session: who logged in, under which
attestation and grant, with what capabilities, then what happened. The
host keys sign it. The server sends it in `RECORD` parts at the end of the
session ([nsh-v1-wire-session.md](nsh-v1-wire-session.md)), and anyone
holding it, the attestation document and the keys of the fleet can check it
offline. All integers are little-endian.

Implemented in: [`userland/nsh_wire/src/record/mod.rs:18`](../../userland/nsh_wire/src/record/mod.rs#L18 "RECORD"), [`userland/nsh_client/src/record/mod.rs:17-21`](../../userland/nsh_client/src/record/mod.rs#L17-L21 "record"). The host signs the footer in [`userland/nsh_server/src/record/footer.rs:31`](../../userland/nsh_server/src/record/footer.rs#L31 "close") and sends the record in `RECORD` parts ([`userland/nsh_wire/src/record/part.rs:17-18`](../../userland/nsh_wire/src/record/part.rs#L17-L18 "RECORD")).

## Pages

| Page | Covers |
|---|---|
| [nsh-v1-record-format.md](nsh-v1-record-format.md) | `nsh-record/1`: the header and the entries. |
| [nsh-v1-record-footer.md](nsh-v1-record-footer.md) | `BOX` entries and the footer. |
| [nsh-v1-record-chain.md](nsh-v1-record-chain.md) | The chain over the entries and `nsh-ckpt/1`. |
| [nsh-v1-record-check.md](nsh-v1-record-check.md) | Checking a record offline, a record without a footer, the result. |
| [nsh-v1-record-keep.md](nsh-v1-record-keep.md) | Keeping records on a host. |
