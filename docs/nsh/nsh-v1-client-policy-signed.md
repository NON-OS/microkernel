# nsh-client-policy/1: signed policies and limits

This page covers how nsh runs under a signed policy and what the policy file does not protect.

## nsh with a signed policy

```
nsh --policy FILE --anchor HEX --state DIR --host NAME --key FILE --grant FILE
```

`--anchor` is the key id of the fleet policy key, 64 hex digits, as
`nsh-enrol client-policy` prints it. `--state` is a directory `nsh` owns;
it keeps the highest serial opened for each anchor in `ANCHOR.serial`, 8
bytes little-endian, written beside and renamed over so a crash leaves the
old serial or the new one. A kept serial that cannot be read is a refusal,
never a 0.

`nsh` opens the file with the kept serial as the floor, then keeps the
serial of the file it opened, then looks up `--host` (lowercased) in the
file, then dials each address the file gives for it, in order, on its
port. No name is resolved, so no DNS query leaves the client. Every check
of [nsh-v1-attest.md](nsh-v1-attest.md) then runs on the host it reached,
against the authorities, releases and withdrawn enrolments of the file.

The policy flags and the loose-file flags (`--connect`, `--fleet`,
`--authority`, `--releases`, `--revoked-enrol`) are two whole ways of
naming the fleet; a command line with any flag of both, or with one way
cut short, is a usage error.

Implemented in: `userland/nsh_client/src/connect/trust.rs`, `signed.rs`,
`serial.rs`. Proofs: `userland/nsh_client_proofs/src/tests/connect_policy.rs`
shows the file address dialled for a name no resolver knows and its
serial kept; an older file refused and never dialled; another signer, a
changed byte, an unnamed host and a kept serial of 3 bytes each refused
with no connection; and each mixed or cut command line refused.
`userland/nsh_server_proofs/src/tests/cli_policy.rs` runs the real client
against the loopback nsh/1 host: with only the signed policy it dials the
address the policy names, passes every check, logs in and runs a command;
with a policy signed by another key it exits 255 and dials nothing.

## What the file does not protect

- **Freshness.** `serial` stops rollback only against a client that has
  seen the newer file. A client given only an old file, never a newer
  one, accepts the old file. `issued_ms` is a claim of the signer, not a
  trusted clock.
- **Addresses.** The file fixes where the client dials. A network that
  answers on such an address still meets the full attestation check: the
  address chooses the peer, the handshake proves it.
- **The anchor itself.** A client pinned to the wrong key id trusts
  whatever that key signs. The key id is checked out of band once.
