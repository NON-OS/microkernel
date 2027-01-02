# Platform state: aarch64

Part of [platform state](platform-state.md): the state of each aarch64 piece.

## aarch64

[aarch64](aarch64.md) holds the port build, boot path and CI cells in
full; this section gives the state of each piece in the marks of [how each claim is marked](platform-state.md#how-each-claim-is-marked).

### What boots in QEMU virt

- **booted (CI, QEMU `virt` with GICv3 and `-cpu max`).** `ci-boot-aarch64.yml` boots fifteen cells and holds each serial log to `scripts/check_aarch64_boot.py`. With the NONOS loader under edk2 or U-Boot, the kernel takes the loader handoff, admits the loader against a boot-root record and enters userspace; in `esp-capsules` it verifies and spawns ramfs, keyring, entropy, crypto and vfs, and proof_io runs at EL0.
- **booted.** A boot without the loader, as `-kernel` starts it, reaches `[NONOS] Core ready` and stops at the bootloader check, since it has no loader evidence (`src/kernel_core/init/entry/loader_refusal.rs`).
- **booted (`-smp` 2, 4 and 8).** Every secondary checks in (`[SMP] online=8 of 8`) and takes its own tick: each enables only its own banked timer PPI (`timer::arm_on_secondary`).
- **booted (`-smp` 2, 8 and 10 on GICv3, 2 and 8 on GICv2).** The secondaries take processes in a kernel with `nonos-smp`: the first process on each CPU prints `[SMP] cpu=N runs user pid P` ([`src/process/scheduler/selection/switching.rs`](../../src/process/scheduler/selection/switching.rs#L67 "runs user pid")), after the CPU has compared its registers with those of the boot CPU ([scheduling](../kernel/scheduler-and-smp-scheduling.md)).
- **design.** Parking reads Aff0 only (`MPIDR & 0xFF`, [`src/arch/aarch64/timer/preemption/install.rs:52`](../../src/arch/aarch64/timer/preemption/install.rs#L52 "arm_on_secondary")), so a core in cluster 1 with Aff0 of 0 would take the boot CPU path.
- **host-tested (`arch_paging_proofs`); FEAT_TTL silicon not run.** Both TLB flush paths take their `vaae1is` operand from `tlbi_operand::vaae1is`, which masks the page number to bits [43:0] and leaves the TTL hint at 0 (`src/arch/aarch64/mmu/tlbi_operand.rs`). Unmasked, a kernel address sets bits [47:44], which a FEAT_TTL core reads as a 64K-granule level 3 hint. QEMU TCG and the Cortex-A76 of the Pi 5 have no FEAT_TTL.

### Pieces for real boards

| Piece | State |
|---|---|
| GICv2 and GICv3, ITS, GICv2m, SGIs for IPIs | booted (v3 under QEMU); host-tested (`gic_proofs`) |
| Apple AIC3 | booted as a probe against a rewritten tree (`apple-aic`); driver host-tested (`apple_proofs`) |
| PSCI over HVC or SMC, spin table | booted (PSCI under QEMU) |
| Broadcast TLBI (`vmalle1is`, `vaae1is`, `aside1is`) | booted; the `vaae1is` operand host-tested |
| SMMUv3 (stage 1, two-level stream table, abort by default) | host-tested (`smmu_proofs`); booted under QEMU: the `esp-desktop` cell gives `iommu=smmuv3` ([`desktop_checks.py:46`](../../scripts/aarch64_boot_checks/desktop_checks.py#L46 "iommu=smmuv3")) and its log says `[SMMU] arm-smmu-v3 in service`; `nix run .#qemu` with `--arch aarch64` asks for it on every boot ([`tools/nonos_qemu/arm.py:103`](../../tools/nonos_qemu/arm.py#L103 "iommu=smmuv3")) |
| SMMUv2 | absent; IORT parses its nodes, and no driver takes them |
| Device tree: memory, GIC, timer, PCIe ECAM, PL011, PL031, SMMU, `iommu-map`, `msi-map`, PSCI, CPUs, reserved memory, TPM | read from the QEMU tree at every boot; host-tested (`fdt_proofs`) |
| ACPI on ARM: MADT GICC, GTDT, SPCR, IORT, PPTT, SRAT, SLIT, HMAT, DBG2 | host-tested parsers; an ACPI-only boot is refused (`src/arch/aarch64/boot/dtb_adapter/parse/acpi.rs`) |
| UEFI loader for aarch64 | booted (`esp`, `esp-userspace`, `uboot-userspace`, `esp-capsules`) |
| Kernel stack guards | booted (`trap-stack-overflow`, `trap-thread-stack`) |
| SME: lazy open, switch, EL0 use | booted (`proof-sme`, `esp-capsules`); SME2 not emulated ([SME](../apple/sme.md)) |
| Display | the GOP framebuffer through the handoff, or the Raspberry Pi mailbox framebuffer; `simple-framebuffer` is found in the tree and not used |
| Desktop | booted under QEMU on a framebuffer alone (`esp-desktop`) and with a virtio GPU ([the desktop](aarch64-build.md#the-desktop)) |
| USB: xHCI, stick, keyboard, tablet | booted under QEMU from one stick behind the SMMU ([the USB stick](aarch64-usb.md)); not run on Apple hardware |
| Power, reboot, sleep | PSCI `SYSTEM_OFF`, `SYSTEM_RESET` and `CPU_SUSPEND` idle states |

### Dead-code warnings

None: `--features nonos-arch-preview` and `--no-default-features --features
microkernel-core,nonos-arch-preview` check with 0 warnings. The items whose only
consumer was x86_64 code were answered without `allow`:

- `zerostate::terminate_critical` and `CRITICAL_TOTAL_MS`: one `terminate_with(off, critical)`
  (`src/security/zerostate/terminate.rs`), which `terminate` calls with `false`; only the
  critical watch of the ACPI broker passes `true`, as only ACPI reports a critical zone or battery.
- `device_secret_caller`: the x86 seal read imports it from `device_proof::gate`.
- the x86 MSI composer (`src/hardware/broker/irq/bind/message.rs`) reads the remapping
  opt-in itself, as only x86 composes a compatibility format message.

### Not on aarch64

- An ACPI-only boot: SystemReady and SBSA boards publish ACPI and no tree, and the kernel takes its platform from a tree.
- A sealed aarch64 image: the Nix image build makes the x86_64 kernel and loader only (`tools/nix/image.nix`).
- The RP1 drivers of the Pi 5 (Ethernet, USB, GPIO behind PCIe), and an SMMU in front of its PCIe: the broker refuses every DMA device there.
