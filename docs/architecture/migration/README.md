# Migration steps

One page for each move of the [migration plan](../13-migration-plan.md): what leaves ring 0, in which order, and what it is checked against.

Read the parent page first; each part below goes deeper into one section of it.

| Page | What it covers |
|---|---|
| [capability-core.md](capability-core.md) | The capability core into the running kernel; current state, steps, measures |
| [elf-loading.md](elf-loading.md) | Capsule ELF loading and relocation out of ring 0; current state, the boundary failure, target design, interface specification |
| [signal-delivery.md](signal-delivery.md) | Kernel signal delivery; current state, the boundary failure, target design, interface specification |
| [spawn-gate.md](spawn-gate.md) | The spawn gate, attestation verification and the image ceiling; current state, the boundary failures, target design, interface specification |
| [tpm-rollback-floor.md](tpm-rollback-floor.md) | The TPM and the rollback floor; current state, the boundary failure, target design, interface specification |
| [vfs-guarded-trees.md](vfs-guarded-trees.md) | The vfs guarded trees; current state, the boundary failure, target design, interface specification |

## See also

- [the migration plan](../13-migration-plan.md)
