# aarch64

What exists of the aarch64 port of NONOS, how to build it and boot it under QEMU, and what is missing before it is a system you can install.

## Status

aarch64 is a preview. The kernel builds only with the `nonos-arch-preview` feature, which `compile_error!` demands for every architecture but x86_64 (`src/lib.rs:28-35`). It targets the QEMU `virt` board. The NONOS UEFI loader builds for it ([booting from the NONOS loader](aarch64-loader.md)), but no release image carries it, and it has not been tested on real hardware in this release. CI builds it and boot-tests it on every pull request: `ci.yml` runs on each `pull_request` and calls both aarch64 workflows (`.github/workflows/ci.yml:7-35`). Whether those jobs pass at this commit is not recorded here.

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

- A sealed image. `nonos-mk-arm-esp` lays out an ESP and `nonos-mk-arm-esp-run` boots it ([booting from the NONOS loader](aarch64-loader.md)), but the Nix image build makes the x86_64 kernel and loader only (`tools/nix/image.nix`), the profiles carry no architecture (`tools/nix/config.nix`), and `tools/nonos_qemu` starts only x86_64 machines. So `make dev-image` has no aarch64 profile, and no maintainer has signed a boot-root record for an aarch64 loader: only a scratch key admits one.
- Booting from ACPI alone. Servers built to SBSA publish ACPI and no device tree, and the kernel reads its platform only from a tree.
- The capsules that link the std platform layer in the desktop (`DESKTOP_STD_TOOL_ARTIFACTS`, `mk/20-build.mk`). They build for `aarch64-nonos-user`: the layer reaches the kernel through one file for the registers of each architecture (`toolchain/nonos-std/sys/pal/nonos/trap.rs`). The arm desktop does not carry them, and none has run on aarch64.
- Checks for every profile. The flake `profileChecks` type-check each profile against `x86_64-nonos.json` only (`tools/nix/checks.nix`).

Tested on the host, and not held by a boot cell of their own: the SMMUv3
(`src/arch/aarch64/iommu/smmu`), PAN on every CPU that has it
(`src/arch/aarch64/security/pan.rs`), TLS through `tpidr_el0`, kept per
thread (`src/arch/aarch64/context/tls.rs`), and GICv2.

## See also

- [Architectures](README.md)
- [aarch64: measured](aarch64-measured.md)
- [x86_64](x86_64.md)
- [riscv64](riscv64.md)
- [Boot handoff](../kernel/boot-handoff.md)
- [IOMMU](../kernel/iommu.md)
- [Make targets](../build/make-targets.md)
