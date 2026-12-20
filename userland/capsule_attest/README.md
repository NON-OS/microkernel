# capsule_attest

## Role

`capsule_attest` is the userland attestation service, `systems.nonos.attest`.
It answers local queries about the running system: what is running and with
which capability mask, each NONOS invariant with a verdict from checking it
against the live process table, and the latest route report from each
anonymity transport. It is a report built from what the kernel answers, not a
cryptographic proof: nothing in a reply is signed.

```text
any local caller net.nym / net.anon
 | |
 | OP_PROOF_* queries | OP_ROUTE_REPORT
 v v
capsule_attest -- MkProcStat (AttestRead) --> kernel process table
 |
 +--> masks, invariant verdicts, route board
```

The kernel STARK and signature checks are described in
[the STARK layer page](../../docs/security/stark-attestation.md); this capsule is
not part of them.

## Parts

- [The microkernel and interface contracts, and authority](docs/contracts.md)
- [The runtime lifecycle and the failure model](docs/lifecycle.md)
- [Files, the wire format, state, build and verification](docs/release.md)

## What it does not do

- No signature on any reply. A remote party cannot tell a reply from this
 capsule from a forged one.
- No remote transport: it answers local callers only.
- No TPM binding: the replies are not quoted.
- Several invariants are not runtime properties; their verdict is always
 `V_UNCHECKED`.
