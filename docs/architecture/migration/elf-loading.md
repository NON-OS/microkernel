# Migration: capsule ELF loading and relocation out of ring 0

Findings: NKA-2026-020 (medium), NKA-2026-021 (low). Target design: [09-target-spawn-and-boot-trust.md](../09-target-spawn-and-boot-trust.md).

## Parts

- [The current state and the boundary failure](elf-loading-current.md)
- [The target design and the interface specification](elf-loading-design.md)
- [The migration steps, the in-place fixes and the risks](elf-loading-steps.md)
