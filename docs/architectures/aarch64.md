# aarch64

What exists of the aarch64 port of NONOS, how to build it and boot it under QEMU, and what is missing before it is a system you can install.

## Status

aarch64 is a preview. The kernel builds only with the `nonos-arch-preview` feature, which `compile_error!` demands for every architecture but x86_64 ([`src/lib.rs:34`](../../src/lib.rs#L34 "compile_error")). It targets the QEMU `virt` board. The NONOS UEFI loader builds for it ([booting from the NONOS loader](aarch64-loader.md)), but no release image carries it, and it has not been tested on real hardware in this release. CI builds it and boot-tests it on every pull request: `ci.yml` runs on each `pull_request` and calls both aarch64 workflows ([ci.yml](../../.github/workflows/ci.yml#L8 "pull_request"), [`.github/workflows/ci.yml:34`](../../.github/workflows/ci.yml#L34 "build-aarch64"), [`.github/workflows/ci.yml:37`](../../.github/workflows/ci.yml#L37 "boot-aarch64")). Whether those jobs pass at this commit is not recorded here.

The missing pieces below are read from the code. No page here gives a date for them.

## Parts

- [Build and boot under QEMU, and the desktop](aarch64-build.md)
- [What CI checks, and the boot path](aarch64-ci.md)
- [What exists, and where a boot stops today](aarch64-code.md)
- [Booting from the NONOS loader](aarch64-loader.md)

## Measured

[aarch64: measured](aarch64-measured.md) gives the syscall and yield
times of the esp-capsules boot under QEMU, and the cost of proving in its
build per proof and in total, each with its command and host.

## What is missing

- A sealed image. `nonos-mk-arm-esp` ([`mk/20-build.mk:233`](../../mk/20-build.mk#L233 "nonos-mk-arm-esp")) lays out an ESP and `nonos-mk-arm-esp-run` ([`mk/20-build.mk:307`](../../mk/20-build.mk#L307 "nonos-mk-arm-esp-run")) boots it ([booting from the NONOS loader](aarch64-loader.md)), but the Nix image build makes the x86_64 kernel and loader only ([`tools/nix/image.nix:240`](../../tools/nix/image.nix#L240 "x86_64-nonos.json"), [`tools/nix/image.nix:328`](../../tools/nix/image.nix#L328 "x86_64-unknown-uefi")), the profiles carry no architecture (`tools/nix/config.nix`), and `tools/nonos_qemu` starts an aarch64 machine only from an ESP directory or, with `--lane usb`, a disk image, never from a sealed image ([arm_usb.py](../../tools/nonos_qemu/arm_usb.py#L55 "NotADirectoryError")). So `make dev-image` has no aarch64 profile, and no maintainer has signed a boot-root record for an aarch64 loader: only a scratch key admits one.
- Booting from ACPI alone. Servers built to SBSA publish ACPI and no device tree, and the kernel reads its platform only from a tree.
- The capsules that link the std platform layer in the desktop (`DESKTOP_STD_TOOL_ARTIFACTS`, [`mk/20-build.mk:1595`](../../mk/20-build.mk#L1595 "DESKTOP_STD_TOOL_ARTIFACTS")). They build for `aarch64-nonos-user`: the layer reaches the kernel through one file for the registers of each architecture ([`toolchain/nonos-std/sys/pal/nonos/mod.rs:15`](../../toolchain/nonos-std/sys/pal/nonos/mod.rs#L15 "trap")). The arm desktop carries six of them, and `tokei`, `dotenv-linter` and `grex` only when named, since its image runs from memory (`ARM_TOOL_SLUGS`, [`mk/15-upstream-arch.mk:18`](../../mk/15-upstream-arch.mk#L18 "ARM_TOOL_SLUGS")). Any other capsule goes in by name, under its own feature (`ARM_DEV_SLUGS`, [`mk/25-arm-tools.mk:16`](../../mk/25-arm-tools.mk#L16 "ARM_DEV_SLUGS")). Under QEMU `virt`, emulated, all nine ran with their version or help option and ended with exit 0 (the `esp-tools` cell, [`tool_checks.py:24`](../../scripts/aarch64_boot_checks/tool_checks.py#L24 "TOOLS")). None has run on Apple hardware.
- Checks for every profile. The flake `profileChecks` type-check each profile against `x86_64-nonos.json` only ([`tools/nix/checks.nix:263`](../../tools/nix/checks.nix#L263 "profileChecks"), [`tools/nix/checks.nix:282`](../../tools/nix/checks.nix#L282 "x86_64-nonos.json")).

Tested on the host, and not held by a boot cell of their own: the SMMUv3
([src/arch/aarch64/iommu/smmu](../../src/arch/aarch64/iommu/mod.rs#L21 "smmu")), PAN on every CPU that has it
([pan.rs](../../src/arch/aarch64/security/mod.rs#L25 "pan")), TLS through `tpidr_el0`, kept per
thread ([tls.rs](../../src/arch/aarch64/context/mod.rs#L28 "tls")), and GICv2.

## See also

- [Architectures](README.md)
- [aarch64: measured](aarch64-measured.md)
- [x86_64](x86_64.md)
- [riscv64](riscv64.md)
- [Boot handoff](../kernel/boot-handoff.md)
- [IOMMU](../kernel/iommu.md)
- [Make targets](../build/make-targets.md)
