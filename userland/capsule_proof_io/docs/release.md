# capsule_proof_io: release and verification

This page covers the release target, the release evidence and checklist, and how the capsule is verified.

## Release target

0.9.2.

## Release evidence

`kernel_proofs` holds the spawn of the capsule
([`proofs_6.rs:59-62`](../../kernel_proofs/src/proofs_6.rs#L59-L62 "proof_io_spawn_tests")). The
attestation-refusal profile (`mk/25-attest-refusal.mk`) boots the spawn gate against the broken
variants and requires their refusal
([`25-attest-refusal.mk:1-4`](../../../mk/25-attest-refusal.mk#L1-L4 "spawn")). The aarch64 boot
checks read the PASS line and fail on a FAIL line
([`firmware_checks.py:40`](../../../scripts/aarch64_boot_checks/firmware_checks.py#L40 "SYSCALL_PROOF"),
[`firmware_checks.py:61`](../../../scripts/aarch64_boot_checks/firmware_checks.py#L61 "CAPSULE_NEVER")).

## Release checklist

- [ ] `CAPSULE_REQUIRED_CAPS` unchanged at `0x18` ([Capsule.mk](../Capsule.mk#L17 "CAPSULE_REQUIRED_CAPS")).
- [ ] The six checks pass under the verified spawn on a `capsule-serial-debug`
      kernel (exit 0).
- [ ] The broken variants are refused by the spawn gate.

## Verification

[`src/main.rs`](../src/main.rs) is the whole capsule on x86_64. The expected errnos (`-38`,
`-14`, `-22`) are fixed by the syscall ABI, and the retired tags resolve as unknown numbers
([`main.rs:36-40`](../src/main.rs#L36-L40 "MDBG_TAG")). `kernel_proofs`, the attestation-refusal
profile and the aarch64 boot checks check the behavior.
