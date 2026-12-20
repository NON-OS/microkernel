# capsule_proof_io: release and verification

This page covers the release target, the release evidence and checklist, and how the capsule is verified.

## Release target

0.9.2.

## Release evidence

`boot_proofs` exercise the capsule under the verified spawn. The
attestation-refusal profile (`mk/25-attest-refusal.mk`) boots the spawn gate
against the broken variants and requires their refusal.

## Release checklist

- [ ] `CAPSULE_REQUIRED_CAPS` unchanged at `0x18`.
- [ ] The five checks pass under the verified spawn on a `capsule-serial-debug`
      kernel (exit 0).
- [ ] The broken variants are refused by the spawn gate.

## Verification

[`src/main.rs`](../src/main.rs) is the whole capsule. The expected errnos (`-38`, `-14`, `-22`)
are fixed by the syscall ABI, and the retired tags resolve as unknown numbers.
`boot_proofs` and the attestation-refusal profile check the behavior end to end.
