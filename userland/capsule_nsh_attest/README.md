# capsule_nsh_attest

## Role

`capsule_nsh_attest` is `nsh.attest`, the half of the nsh/1 server that holds
the secrets of the machine. It answers `nsh.front` alone, and gives it:

- the kernel attestation document for the challenge of each handshake, and the
  the entries of the registry;
- the host hybrid public keys, and its signatures, made with keys this
  machine made at its first boot and sealed to its TPM;
- the records of the machine for each connection;
- the answer of its TPM to the credential the operator puts back at
  enrolment, activated against its EK.

No host secret leaves this capsule. The protocol is in
[nsh/1](../../docs/nsh/README.md), and the first boot of the server profile, seal
and enrolment are in the [runbook](../../docs/nsh/nsh-server-runbook.md).

## Microkernel contract

```text
CAPSULE_REQUIRED_CAPS = 0x8000080000079
service    nsh.attest                    (service:4486)
reply      endpoint.nsh.attest.reply     (reply:4487)
```

The manifest grants `CoreExec`, `IPC`, `Memory`, `Crypto`, `FileSystem`,
`AttestRead` and `Enrol`: the TPM endorsement key, its certificate, the
attestation key and credential activation for enrolment, never the device
secret or an AK signature. It does not grant `Network`: the capsule has no way to reach the
network, so a fault in the code that faces it cannot carry the keys away.
`Debug` is granted only to a build that compiles `capsule-serial-debug`.

The kernel starts the capsule only when the image is built with
`nonos-capsule-nsh-attest`, which the `nonos-server` feature turns on. It
answers the one measured process the kernel bound the name `nsh.front` to, and
refuses any other sender.

## Layout

| File | What it holds |
|---|---|
| `main.rs` | startup |
| `server.rs`, `caller.rs` | the service loop, and the one-caller rule: `nsh.front` and no one else |
| `request.rs`, `reply.rs` | the frames to and from `nsh.front` |
| `attest.rs` | the two answers that need `AttestRead`: the `NONOSATT` v5 document over a challenge, and the attestation registry |
| `credential.rs`, `activation.rs` | the credential the operator puts under `/nonos/nsh`, activated by the TPM once a boot for each pair, and the answer written beside it |
| `challenge.rs`, `anchor.rs` | the enrolment request challenge and nonce text, and the anchor of the role table as the operator puts it on the machine |
| `keys/` | the hybrid keys of the host, held here and by no other capsule |
| `store.rs` | the store of the machine through the VFS: the sealed host keys, the enrolment request, the records |
| `records.rs` | the records of the machine, read for each connection and handed to `nsh.front` |
| `rng.rs`, `said.rs` | the kernel random source, and the serial lines about the keys and records |

## Proofs

The server is proved against the client, in memory and over TCP, by
`userland/nsh_server_proofs`. The credential step is proved against the
registrar in `userland/nsh_front_proofs` (`tests/credential.rs`). The document and quote checks are proved by
`userland/nsh_attest_proofs`.
