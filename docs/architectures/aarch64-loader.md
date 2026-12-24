# aarch64: booting from the NONOS loader

How the NONOS UEFI loader is built for aarch64, and how an ESP with it is laid
out and booted.

## Booting from the NONOS loader

`nonos-bootloader` builds for `aarch64-unknown-uefi`. The loader verifies the kernel as it does on x86_64, then leaves UEFI by the arm64 boot protocol:
- It takes the device tree from the UEFI configuration table ([`nonos-bootloader/src/arch/aarch64/dtb.rs:35`](../../nonos-bootloader/src/arch/aarch64/dtb.rs#L35 "device_tree")). Firmware that publishes ACPI and no tree, as AAVMF does on `virt` unless started with `acpi=off`, is refused: the loader says why on the console and halts, since the kernel takes its platform from the tree ([`nonos-bootloader/src/handoff/exit/no_tree.rs:25`](../../nonos-bootloader/src/handoff/exit/no_tree.rs#L25 "refuse_no_tree")).
- It places the kernel, a self-relocating ET_DYN, in a 2 MiB aligned block at its link offset, across the size its arm64 Image header claims, so the boot stack past the last segment belongs to the kernel ([`nonos-bootloader/src/loader/core/exec/placement.rs:46`](../../nonos-bootloader/src/loader/core/exec/placement.rs#L46 "place_image"); [footprint](../../nonos-bootloader/src/loader/core/exec/footprint.rs#L38 "footprint")). Anything else, an ET_EXEC or an image linked high, and an image with no Image header, is refused rather than moved ([route](../../nonos-bootloader/src/loader/core/exec/image_rules.rs#L35 "route") and [footprint_rule](../../nonos-bootloader/src/loader/core/exec/image_rules.rs#L49 "footprint_rule")).
- After `ExitBootServices` it cleans its own allocations and the tree to the point of coherency by address ([clean_handed_over](../../nonos-bootloader/src/arch/aarch64/exit/clean.rs#L31 "clean_handed_over")), then masks interrupts, turns the data cache off, cleans every cache level by set and way with a barrier after each level, turns the MMU and instruction cache off and branches with `x0` the tree and `x1` the handoff ([asm](../../nonos-bootloader/src/arch/aarch64/mod.rs#L20 "asm"), `enter_kernel.S` there).
- Its entropy needs the UEFI RNG protocol or RNDR, or it refuses the boot ([strong_enough](../../nonos-bootloader/src/entropy/strong_rule.rs#L34 "strong_enough")).

The kernel takes the handoff in `x1` beside the tree in `x0` ([take](../../src/arch/aarch64/boot/loader/take.rs#L38 "take")). The handoff is the same `BootHandoffV1` as on x86_64; it is copied while the MMU is off and installed through the same checks, and a non-zero `x1` that is not a whole, current handoff refuses the boot. With a handoff, free RAM comes from the EFI map of the loader: Conventional memory only, as on x86_64, and of that only write-back memory not set aside for a specific purpose. The tree calls RAM available that the handoff, the map and the runtime services still hold. Each free run is then held inside the RAM of the tree, which is what the direct map covers, and below where the direct map stops ([ram](../../src/arch/aarch64/boot/memory/ram.rs#L36 "ram"); [within](../../src/arch/aarch64/boot/memory/clip.rs#L29 "within")). The TPM driver of the kernel reads its register window from the `tcg,tpm-tis-mmio` node of the tree ([`src/arch/fdt/find/tpm/find.rs:24`](../../src/arch/fdt/find/tpm/find.rs#L24 "TIS_MMIO")), and the loader uses only the TCG2 protocol of the firmware on Arm.

Under QEMU with AAVMF (`-M virt,gic-version=3,acpi=off -cpu max`), with throwaway keys, the serial log reads:

```
  [CRYPTO] Ed25519 verify ....................... [PASS]
  [CRYPTO] ML-DSA-65 verify .................... [PASS]
[NONOS] dtb at 0x0000000047EF6000
[BOOT] NONOS loader handoff taken: kernel verified=1 secure boot=0
[MEM] phys init OK
[NONOS] Core ready
[BOOT-ATTEST] bootloader not checked: no boot-root record or trailer
[ERROR] bootloader not admitted by the check of the kernel; stopping
```

That boot had no boot-root record, which only a policy key signs, so it stops at the same check. `nonos-mk-arm-esp` packs one when it can: it enrolls the aarch64 loader under a root of its own beside the build, then takes the record from `ARM_BOOT_ROOT_APPROVAL` when a maintainer has signed one for that root, or has the device policy key at `DEVICE_POLICY_KEY` sign it, and puts both where the loader reads them, `\EFI\nonos\bootloader.trailer` and `\EFI\nonos\boot_root.approval` ([`mk/20-build.mk:268`](../../mk/20-build.mk#L268 "nonos-mk-arm-boot-evidence"), [`mk/20-build.mk:258`](../../mk/20-build.mk#L258 "bootloader.trailer")). With neither, the ESP is as above. With a scratch policy key the kernel was built with, the same boot goes on:

```
[BOOT-ATTEST] bootloader self-reported, not measured: enrolled, epoch 1
[UKERNEL] Creating init
[UKERNEL] Entering userspace
[INIT] Starting
[INIT] Capsules spawned
```

The core profile starts no capsules, so each of those of init says it is not built into this kernel. `ARM_CAPSULES` names capsules for the kernel to carry: `nonos-mk-arm` builds, signs and enrolls each for `aarch64-nonos-user` first, then builds the kernel with their `nonos-capsule-<slug>` features under `nonos-production` ([`mk/20-build.mk:1352`](../../mk/20-build.mk#L1352 "ARM_KERNEL_FEATURES"), [`mk/20-build.mk:1269`](../../mk/20-build.mk#L1269 "nonos-mk-arm")).

Three targets build and boot this chain:

```
make nonos-mk-arm-bootloader ARM_KERNEL_ATTEST_ROOT_BIN=<root>
make nonos-mk-arm-esp
make nonos-mk-arm-esp-run
```

- `nonos-mk-arm-bootloader` ([`mk/20-build.mk:199`](../../mk/20-build.mk#L199 "nonos-mk-arm-bootloader")) builds the loader for `aarch64-unknown-uefi` with the x86_64 loader keys, flags and default policy. The loader refuses every kernel when its attestation root is zero, in every policy ([handle_failed_attestation](../../nonos-bootloader/src/boot/crypto/signature/error.rs#L74 "handle_failed_attestation")), so `ARM_KERNEL_ATTEST_ROOT_BIN` names an aarch64 kernel enrolled root; the x86_64 root is never used for it.
- `nonos-mk-arm-esp` builds the kernel, enrolls a copy of its ELF with `nonos-stark-enroll`, signs that copy with `sign-kernel`, embeds the trailer and builds the loader against the root, all with the tools of the x86_64 chain. It lays out `target/esp-aarch64` with `EFI/Boot/BOOTAA64.EFI` and `EFI/nonos/kernel.bin` ([`mk/20-build.mk:254`](../../mk/20-build.mk#L254 "BOOTAA64")).
- `nonos-mk-arm-esp-run` boots that ESP with `acpi=off`, four CPUs and the edk2 aarch64 firmware, which the shell of the flake names in `AAVMF` and `AAVMF_VARS` ([`mk/20-build.mk:313`](../../mk/20-build.mk#L313 "acpi=off")).
