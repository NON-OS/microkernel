# Diagrams: the system, start-up, trust and hardware

This page holds the diagrams of the whole system, the start-up path, trust and rights, and the hardware path.

## The system

![The kernel in ring 0 and everything else in ring 3](../media/diagram-layers.svg)

*Figure 1. The kernel in ring 0 and everything else in ring 3. Sources: [`docs/overview/architecture.md`](architecture.md).*

![What a program can reach](../media/diagram-the-box.svg)

*Figure 2. What a program can reach. Sources: [`docs/using/linux-box.md`](../using/linux-box.md), [`docs/using/marketplace.md`](../using/marketplace.md).*

## Starting up

![The boot, stage by stage](../media/diagram-boot-steps.svg)

*Figure 3. The boot, stage by stage. Sources: [`nonos-bootloader/src/entry/pipeline.rs:28`](../../nonos-bootloader/src/entry/pipeline.rs#L28 "run_verified_boot"), [`nonos-bootloader/src/display/boot/steps.rs:45`](../../nonos-bootloader/src/display/boot/steps.rs#L45 "set").*

![The boot chain and the TPM registers each stage uses](../media/diagram-boot-chain.svg)

*Figure 4. The boot chain and the TPM registers each stage uses. Sources: [`docs/security/boot-chain-and-signatures.md`](../security/boot-chain-and-signatures.md), [`docs/security/measured-boot-and-tpm.md`](../security/measured-boot-and-tpm.md).*

![From the hand-off to the first process](../media/diagram-kernel-entry.svg)

*Figure 5. From the hand-off to the first process. Sources: [`src/nonos_main.rs:56`](../../src/nonos_main.rs#L56 "kernel_entry"), [`src/kernel_core/init/entry/microkernel_init.rs:33`](../../src/kernel_core/init/entry/microkernel_init.rs#L33 "microkernel_init").*

## Trust and rights

![Who proves and who verifies](../media/diagram-who-proves.svg)

*Figure 6. Who proves and who verifies. Sources: [`docs/security/stark-attestation.md`](../security/stark-attestation.md).*

![Capsule admission](../media/diagram-capsule-admission.svg)

*Figure 7. Capsule admission. Sources: [`docs/security/stark-attestation.md`](../security/stark-attestation.md).*

![The spawn path, check by check](../media/diagram-capsule-spawn.svg)

*Figure 8. The spawn path, check by check. Sources: [`docs/kernel/processes-and-spawn-gate.md`](../kernel/processes-and-spawn-gate.md), [`src/kernel_core/process_spawn/capsule_spawn/runner/preflight.rs:30`](../../src/kernel_core/process_spawn/capsule_spawn/runner/preflight.rs#L30 "run").*

![The capability check on every system call](../media/diagram-capability-check.svg)

*Figure 9. The capability check on every system call. Sources: [`docs/kernel/syscalls.md`](../kernel/syscalls.md), [`docs/kernel/capabilities.md`](../kernel/capabilities.md).*

![The capability bits](../media/diagram-capability-bits.svg)

*Figure 10. The capability bits. The figure shows forty; the code defines 52, from `CoreExec` at bit 0 ([`src/capabilities/types/defs.rs:20`](../../src/capabilities/types/defs.rs#L20 "CoreExec")). Sources: [`abi/caps.toml:5`](../../abi/caps.toml#L5 "bits"), [`docs/abi/capabilities-what-a-capability.md`](../abi/capabilities-what-a-capability.md).*

![IPC between capsules: the gates on a send](../media/diagram-ipc-gates.svg)

*Figure 11. IPC between capsules: the gates on a send. Sources: [`docs/kernel/ipc.md`](../kernel/ipc.md).*

## Hardware

![How a driver capsule gets at its device](../media/diagram-driver-broker.svg)

*Figure 12. How a driver capsule gets at its device. Sources: [`docs/kernel/hardware-broker.md`](../kernel/hardware-broker.md), [`docs/kernel/hardware-broker-mmio-dma.md`](../kernel/hardware-broker-mmio-dma.md).*

![Where a driver DMA can go](../media/diagram-iommu-domains.svg)

*Figure 13. Where a driver DMA can go. Sources: [`docs/kernel/iommu-per-capsule-domains.md`](../kernel/iommu-per-capsule-domains.md), [`docs/release/0.9.3-security-limits.md`](../release/0.9.3-security-limits.md).*

![The one way the machine powers off](../media/diagram-power-off-wipe.svg)

*Figure 14. The one way the machine powers off. Sources: [`docs/security/device-secrets-and-keys.md`](../security/device-secrets-and-keys.md), [`src/security/zerostate/terminate.rs:51`](../../src/security/zerostate/terminate.rs#L51 "terminate").*
