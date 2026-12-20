# Migration: the TPM and the rollback floor

Finding: NKA-2026-006 (low, adversary A3: physical access or another operating system on the same machine). Target: the TPM is a userland service; [04-classification.md](../04-classification.md) and [09-target-spawn-and-boot-trust.md](../09-target-spawn-and-boot-trust.md).

## Parts

- [The current state and the boundary failure](tpm-rollback-floor-current.md)
- [The target design: the floor, the TPM service and what stays in ring 0](tpm-rollback-floor-design.md)
- [The interface specification and the interim hierarchy seal](tpm-rollback-floor-interface.md)
- [The migration steps, the in-place fix and the risks](tpm-rollback-floor-steps.md)
