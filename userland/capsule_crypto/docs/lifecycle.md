# capsule_crypto: lifecycle and failures

This page covers what the capsule keeps, its runtime lifecycle, its failure model, and what is implemented today.

## Privacy and persistence

Request buffers are processed in capsule memory and replies are returned over
IPC. The capsule persists no plaintexts, digests, signatures or keys. Transient
operation buffers are wiped (`userland/capsule_crypto/src/server/wipe.rs`). Long-lived secret storage
belongs to `capsule_keyring`, not here.

## Runtime lifecycle

Spawned once at init through the verified path, after the entropy capsule. It
registers `service:4102:crypto_pool`, then loops: `MkIpcRecv` for a request,
dispatch, `MkIpcSend` for the reply. It keeps no session between requests. On a
fatal setup failure it calls `MkExit`; the supervisor restarts it, and the
kernel client reports a dead or restarted capsule with an errno of its own.

## Failure model

Unsupported op, malformed payload, oversized input, verification failure or a
crypto backend failure return explicit protocol errors (`userland/capsule_crypto/src/protocol/errno.rs`).
The kernel client maps them to errnos: an authentication failure is `EBADMSG`
for the AEAD open calls. A reply never carries a partial or fabricated result.

## Current implemented surface

The operations in the table of the [interface contract](contracts.md#interface-contract), served by the handlers under
`userland/capsule_crypto/src/server/handlers`. Nothing else: no key store, no persistent state, no
second code path.
