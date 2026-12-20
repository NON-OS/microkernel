# Target kernel: spawn and boot trust

How a capsule comes to run once ELF parsing and attestation verification leave ring 0, how the kernel still knows what runs, and how it trusts a userland verifier answer. The per-finding migration steps are in [migration/elf-loading.md](migration/elf-loading.md) and [migration/spawn-gate.md](migration/spawn-gate.md).

## Parts

- [Spawn today and in the target: the two checks and the load digest](09-target-spawn-and-boot-trust-spawn.md)
- [The cost of measuring, binding, the trusted set, store capsules and Linux guests](09-target-spawn-and-boot-trust-measurement.md)
- [Boot trust, PCR 14, receipts and kernel-recorded facts](09-target-spawn-and-boot-trust-boot.md)
