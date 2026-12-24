# What a machine needs to start NONOS 0.9.4

Each need of the boot path, with the code or doc line it rests on. Part of
[Machines that should start NONOS 0.9.4](README.md). None of it is read from a boot on real hardware.

## The needs

- An x86_64 processor. The image carries one loader, `EFI/BOOT/BOOTX64.EFI`, and an x86_64 kernel
  ([`tools/nonos_seal/esp.py:40`](../../tools/nonos_seal/esp.py#L40 "BOOTX64")).
- UEFI firmware. There is no legacy BIOS path
  ([`docs/install/requirements.md:19`](../../docs/install/requirements.md#L19 "BIOS")).
- The NX bit and at least 36 bits of physical address. The loader stops without them
  ([`hardware.rs:32-34`](../../nonos-bootloader/src/boot/security/hardware.rs#L32-L34 "NX")),
  and the kernel stops without NX
  ([`init_vm_and_protection.rs:40`](../../src/kernel_core/init/entry/init_vm_and_protection.rs#L40 "init_mmu")).
- SMEP and SMAP. A release kernel stops without either
  ([`src/memory/mmu/types/protection.rs:58-62`](../../src/memory/mmu/types/protection.rs#L58-L62 "SMEP"),
  [`init_vm_and_protection.rs:58-64`](../../src/kernel_core/init/entry/init_vm_and_protection.rs#L58-L64 "release")).
  The Standard image is a release kernel: every loader policy but `dev-qemu` adds `nonos-release`
  ([`tools/nix/config.nix:287`](../../tools/nix/config.nix#L287 "nonos-release")).
  UMIP is optional; without it the boot log says so
  ([`init_vm_and_protection.rs:66-67`](../../src/kernel_core/init/entry/init_vm_and_protection.rs#L66-L67 "UMIP")).
- x2APIC is optional: the kernel also runs the local APIC in xAPIC mode
  ([`src/arch/x86_64/interrupt/apic/init.rs:66`](../../src/arch/x86_64/interrupt/apic/init.rs#L66 "xAPIC")).
  XSAVE and AVX are optional: without them the kernel leaves AVX state off
  ([`src/arch/x86_64/boot/validation/sse_avx.rs:34`](../../src/arch/x86_64/boot/validation/sse_avx.rs#L34 "xsave")).
- An entropy source: the CPU RNG, else the firmware RNG seed, else the TPM. With none of them the boot stops
  ([`src/crypto/util/rng/entropy/boot_rule.rs:34-44`](../../src/crypto/util/rng/entropy/boot_rule.rs#L34-L44 "decide")).
- For a picture, a UEFI GOP with a linear 32-bit mode. Without one the machine runs with no display
  ([`docs/hardware/gpu.md:23-26`](../../docs/hardware/gpu.md#L23-L26 "GOP")).
  With one, the desktop runs at that one mode, with no acceleration
  ([`docs/hardware/gpu.md:21-22`](../../docs/hardware/gpu.md#L21-L22 "acceleration")).
- One core or more. NONOS starts every core the firmware enables, up to 256
  ([`src/arch/x86_64/gdt/constants.rs:17`](../../src/arch/x86_64/gdt/constants.rs#L17 "MAX_CPUS")).
- Memory: the release sets no minimum
  ([`docs/install/requirements.md:46`](../../docs/install/requirements.md#L46 "minimum")).
  The QEMU boots use 8G, and Qwen, Linux programs and a second window need more than 2G
  ([`tools/nonos_qemu/options.py:60`](../../tools/nonos_qemu/options.py#L60 "mem")).
- TPM 2.0: optional for the Standard, Safe Mode, Recovery and Install entries, needed for Air-Gapped and Hardened
  ([`docs/install/requirements.md:29-31`](../../docs/install/requirements.md#L29-L31 "optional")).
  Without one there is no rollback floor, no key for an installed data volume and no remembered Wi-Fi network
  ([`docs/install/requirements.md:39-42`](../../docs/install/requirements.md#L39-L42 "TPM")).
- Secure Boot off, unless the NONOS db certificate is enrolled
  ([`docs/install/requirements.md:35`](../../docs/install/requirements.md#L35 "enrolled")).
  With Secure Boot on and only the factory keys, the firmware refuses the loader
  ([`docs/hardware/failures.md:21`](../../docs/hardware/failures.md#L21 "Microsoft")).
- An IOMMU (VT-d or AMD-Vi) switched on, or a choice at the boot menu. With no unit in service a Standard boot
  stops and names two ways on: turn VT-d or AMD-Vi on, or choose the No DMA protection entry
  ([`src/memory/iommu/no_iommu_refusal.rs:28-29`](../../src/memory/iommu/no_iommu_refusal.rs#L28-L29 "VT-d")).
  Hardened and Air-Gapped stop with no IOMMU
  ([`src/memory/iommu/no_iommu_refusal.rs:25-26`](../../src/memory/iommu/no_iommu_refusal.rs#L25-L26 "hardened")).
  AMD-Vi is built into every kernel
  ([`Cargo.toml:1585`](../../Cargo.toml#L1585 "nonos-iommu-amdvi")), and no AMD machine is recorded
  ([`docs/hardware/coverage-platform.md:10`](../../docs/hardware/coverage-platform.md#L10 "AMD")).
  The boot matrix runs its QEMU AMD IOMMU as a unit the kernel does not put in service
  ([`scripts/bootmatrix/iommu.py:36`](../../scripts/bootmatrix/iommu.py#L36 "amd-iommu")), so whether a real
  AMD-Vi is put in service is not recorded; where it is not, a Standard boot stops at the choice above.
- To install: an NVMe disk, or SATA on AHCI, of 2177 MiB or more with 512-byte blocks
  ([`docs/install/requirements.md:66-68`](../../docs/install/requirements.md#L66-L68 "NVMe")).
  With Intel RST or VMD on, set the storage mode to AHCI; VMD bring-up has not run on a machine
  ([`docs/install/requirements.md:69`](../../docs/install/requirements.md#L69 "VMD")).
- Once the boot is up, the census says for each device class whether it is up, absent, missing or held
  ([`src/hardware/boot_census/rule.rs:17-21`](../../src/hardware/boot_census/rule.rs#L17-L21 "census")).
  About and the hardware report show the same lines
  ([`src/syscall/microkernel/boot_census.rs:17-19`](../../src/syscall/microkernel/boot_census.rs#L17-L19 "About")).
