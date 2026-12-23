# nsh-client-policy/1: signed policies and limits

This page covers how nsh runs under a signed policy and what the policy file does not protect.

## nsh with a signed policy

```
nsh --policy FILE --anchor HEX --state DIR --host NAME --key FILE --grant FILE
```

`--anchor` is the key id of the fleet policy key, 64 hex digits
([`userland/nsh_client/src/connect/trust.rs:69`](../../userland/nsh_client/src/connect/trust.rs#L69 "anchor")), as
`nsh-enrol client-policy` prints it
([`tools/nsh-enrol/src/cli/client_policy.rs:60`](../../tools/nsh-enrol/src/cli/client_policy.rs#L60 "println")). `--state` is a directory `nsh` owns;
it keeps the highest serial opened for each anchor in `ANCHOR.serial`
([`userland/nsh_client/src/connect/serial.rs:27`](../../userland/nsh_client/src/connect/serial.rs#L27 "path")), 8
bytes little-endian, written beside and renamed over so a crash leaves the
old serial or the new one ([`userland/nsh_client/src/connect/serial.rs:46`](../../userland/nsh_client/src/connect/serial.rs#L46 "keep")). A kept serial that cannot be read is a refusal,
never a 0 ([`userland/nsh_client/src/connect/serial.rs:32`](../../userland/nsh_client/src/connect/serial.rs#L32 "kept")).

`nsh` opens the file with the kept serial as the floor, then keeps the
serial of the file it opened, then looks up `--host` (lowercased,
[`userland/nsh_client/src/connect/args.rs:76`](../../userland/nsh_client/src/connect/args.rs#L76 "to_ascii_lowercase")) in the
file ([`userland/nsh_client/src/connect/signed.rs:40`](../../userland/nsh_client/src/connect/signed.rs#L40 "signed")), then dials each address the file gives for it, in order, on its
port ([`userland/nsh_client/src/connect/dial.rs:71`](../../userland/nsh_client/src/connect/dial.rs#L71 "dial")). No name is resolved, so no DNS query leaves the client
([`userland/nsh_client/src/connect/signed.rs:53`](../../userland/nsh_client/src/connect/signed.rs#L53 "SocketAddr")). Every check
of [nsh-v1-attest.md](nsh-v1-attest.md) then runs on the host it reached,
against the authorities, releases and withdrawn enrolments of the file.

The policy flags and the loose-file flags (`--connect`, `--fleet`,
`--authority`, `--releases`, `--revoked-enrol`, `--files-sha256`) are two
whole ways of naming the fleet; a command line with any flag of both, or with one way
cut short, is a usage error ([`userland/nsh_client/src/connect/trust.rs:50`](../../userland/nsh_client/src/connect/trust.rs#L50 "trust"), [`userland/nsh_client/src/connect/trust.rs:45`](../../userland/nsh_client/src/connect/trust.rs#L45 "FILES")).

Proofs: [connect_policy.rs](../../userland/nsh_client_proofs/src/tests/connect_policy.rs#L69 "the_file_address_is_dialled_and_its_serial_kept")
shows the file address dialled for a name no resolver knows and its
serial kept; [an older file](../../userland/nsh_client_proofs/src/tests/connect_policy.rs#L78 "an_older_file_is_refused_and_never_dialled") refused and never dialled;
[another signer](../../userland/nsh_client_proofs/src/tests/connect_policy.rs#L86 "another_signer_an_unnamed_host_or_a_broken_serial_is_refused"), a
changed byte, an unnamed host and a kept serial of 3 bytes each refused
with no connection; and [each mixed or cut command line](../../userland/nsh_client_proofs/src/tests/connect_policy.rs#L103 "one_way_of_trust_is_named_whole_or_usage_is_refused") refused.
[cli_policy.rs](../../userland/nsh_server_proofs/src/tests/cli_policy.rs#L73 "nsh_dials_the_address_the_signed_policy_names_and_logs_in") runs the real client
against the loopback nsh/1 host: with only the signed policy it dials the
address the policy names, passes every check, logs in and runs a command;
with a policy signed by another key it exits 255 and dials nothing
([`userland/nsh_server_proofs/src/tests/cli_policy.rs:93`](../../userland/nsh_server_proofs/src/tests/cli_policy.rs#L93 "status")).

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
