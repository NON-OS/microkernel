# Architectures

NONOS ships on x86_64. aarch64 is a preview that boots under QEMU `virt` into userspace and carries the Apple silicon path, and riscv64 boots under QEMU `virt` as far as the kernel check of its loader. A kernel for any architecture but x86_64 stops at `compile_error!` unless `nonos-arch-preview` is on, so a release cannot ship another architecture by accident ([`src/lib.rs:30`](../src/lib.rs#L30 "compile_error")). Part of [NONOS documentation](README.md); the full pages are under [architectures/](architectures/README.md).

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    shared[shared kernel]:::ring0 -->|ArchOps| x86[x86_64 backend]:::ring0
    shared -->|ArchOps, preview| arm[aarch64 backend]:::ring0
    shared -->|ArchOps, preview| rv[riscv64 backend]:::ring0
    x86 -->|UEFI loader| pc[PC hardware, release]:::trusted
    arm -->|edk2 or U-Boot, NONOS loader| virt[QEMU virt, userspace]:::ring3
    arm -->|first stage under iBoot| mac[Apple M5, no run filed]:::ring0
    rv -->|OpenSBI, no loader| stop[stops at the loader check]:::refused
    classDef ring0 fill:#e8eef8,stroke:#4a6fa5,color:#1f2328
    classDef ring3 fill:#eef5ea,stroke:#4f7f3a,color:#1f2328
    classDef trusted fill:#f1ecf8,stroke:#6a4fa5,color:#1f2328
    classDef refused fill:#f8ecec,stroke:#a54f4f,color:#1f2328,stroke-dasharray:4 3
```

Shared code reaches the CPU through the `ArchOps` trait ([`src/arch/abi.rs:36`](../src/arch/abi.rs#L36 "ArchOps")), and `Arch` names the backend of the target ([`src/arch/mod.rs:108`](../src/arch/mod.rs#L108 "Aarch64")). [How a port plugs in](architectures/README.md#how-a-port-plugs-in) gives the rest.

## x86_64: the release target

The only architecture that builds without `nonos-arch-preview`, the only one the blocking CI boot check boots, and the one every [build profile](overview/glossary-boot-root-record.md#profile) targets ([x86_64](architectures/x86_64.md)). The UEFI loader `nonos-bootloader` is built for `x86_64-unknown-uefi` and verifies the kernel before it runs it ([`mk/20-build.mk:69`](../mk/20-build.mk#L69 "nonos_boot")). One hardware report covers real hardware, an Intel Gemini Lake laptop of 6 October 2026 ([`x86_64.md:11`](architectures/x86_64.md#on-real-hardware "Gemini")).

## aarch64: the preview

- **What boots under QEMU `virt`.** `nonos-mk-arm` builds the kernel with `nonos-arch-preview` ([`mk/20-build.mk:1250`](../mk/20-build.mk#L1250 "nonos-mk-arm")). `nonos-mk-arm-esp` lays out an ESP with the NONOS loader for `aarch64-unknown-uefi` ([`mk/20-build.mk:230`](../mk/20-build.mk#L230 "nonos-mk-arm-esp")); edk2 or U-Boot boots it, the loader verifies the kernel, and with a boot-root record the kernel trusts it enters userspace to `[INIT] Capsules spawned` ([`firmware_checks.py:31`](../scripts/aarch64_boot_checks/firmware_checks.py#L31 "USER_MARKERS")). A boot without a loader stops at the kernel check of the loader, by design ([where a boot stops](architectures/aarch64-code.md#where-a-boot-stops-today)).
- **CI.** `ci-boot-aarch64.yml` boots fourteen cells under QEMU, from trap proofs to `esp-capsules`, and the `apple-stage1` job ([`ci-boot-aarch64.yml:92`](../.github/workflows/ci-boot-aarch64.yml#L92 "matrix")). [What CI checks](architectures/aarch64-ci.md#what-ci-checks) describes each cell.
- **The backend.** `src/arch/aarch64` holds 739 tracked files and 41910 lines, headers included (`git ls-files`, counted 2026-12-14): GICv2 and v3, the SMMUv3, PSCI, the MMU, pointer authentication, BTI and MTE, and the Apple drivers ([module table](architectures/aarch64-code.md#what-exists)).
- **SME and NEON in Tide.** The kernel offers SME to tasks and saves it per task with TPIDR2_EL0 ([`sme_switch.rs:47`](../src/arch/aarch64/fpu/sme_switch.rs#L47 "offered")); the `proof-sme` and `esp-capsules` cells hold it under QEMU, and SME2 is not emulated ([SME](apple/sme.md)). Tide builds NEON, SDOT and SME kernel classes and takes the last one the CPU runs ([`class.rs:58`](../userland/tide_engine/src/kernels/class.rs#L58 "BUILT")).
- **arm64 Linux guests.** The Linux personality maps an arm64 call to its x86_64 counterpart and serves it with the same code; one with no counterpart is `ENOSYS` ([`lookup.rs:23`](../userland/capsule_linux/src/linux/abi/arm64/lookup.rs#L23 "to_x86_64")). Row O-L3, aarch64 Linux binaries on the M5, is open ([`os-apps.md:42`](release/0.9.4/os-apps.md#linux-applications "O-L3")).
- **The Apple path.** iBoot enters `nonos-apple-stage1`, which measures itself, checks the carried kernel and writes its device tree; the kernel drives the AIC3, DART, ASC and RTKit, and the SMC. It is held under QEMU and host tests, and no run from the M5 is filed ([Apple silicon](apple/README.md)).
- **Measured.** Syscall and yield times of the `esp-capsules` boot under QEMU TCG, which bound nothing on hardware ([aarch64: measured](architectures/aarch64-measured.md)).

## riscv64: what exists

The kernel builds for `riscv64gc-unknown-none-elf` and boots under QEMU `virt` with OpenSBI through its VM layer to `[NONOS] Core ready`, then stops at the check of the loader, as every kernel QEMU starts without a loader does ([`check_riscv64_boot.py:42`](../scripts/check_riscv64_boot.py#L42 "Core")). `nonos-mk-riscv-boot-check` holds that log ([`mk/23-riscv.mk:18`](../mk/23-riscv.mk#L18 "nonos-mk-riscv-boot-check")), and CI runs it in the aarch64 build workflow ([`ci-build-aarch64.yml:72`](../.github/workflows/ci-build-aarch64.yml#L72 "nonos-mk-riscv-boot-check")). There is no loader, no image, no wall clock, no IPI and no run on real hardware ([not on riscv64](architectures/riscv64.md#not-on-riscv64)).

## The three compared

| | x86_64 | aarch64 | riscv64 |
|---|---|---|---|
| support | release target | preview | not supported |
| backend (tracked files, lines) | `src/arch/x86_64/`, 1057, 60015 | `src/arch/aarch64/`, 739, 41910 | `src/arch/riscv64/`, 218, 9532 |
| kernel target file | `x86_64-nonos.json` | `aarch64-nonos.json` | rustc `riscv64gc-unknown-none-elf` |
| linker script | `linker.ld` | `linker_aarch64.ld` | `linker_riscv64.ld` |
| capsule target file | `userland/x86_64-nonos-user.json` | `userland/aarch64-nonos-user.json` | `userland/riscv64-nonos-user.json` |
| loader | `nonos-bootloader`, UEFI | `nonos-bootloader` for `aarch64-unknown-uefi`; `nonos-apple-stage1` on Apple silicon | none |
| furthest boot | real hardware, one report | QEMU `virt` userspace; no hardware | QEMU `virt` to `[NONOS] Core ready` |
| CI | build, boot check, boot matrix | build, fourteen boot cells, `apple-stage1` | build and boot check |

Counts are from `git ls-files` on 2026-12-14. [architectures/README.md](architectures/README.md) gives older counts, 937, 292 and 218 files.

## Pages

| Page | What it covers |
|---|---|
| [architectures/README.md](architectures/README.md) | Support level, what each port has, how a port plugs in through `ArchOps` |
| [architectures/x86_64.md](architectures/x86_64.md) | The release target: CPU requirements, boot path, where each part lives |
| [architectures/aarch64.md](architectures/aarch64.md) | Building and booting under QEMU, the CI cells, the loader chain, what is missing |
| [architectures/aarch64-measured.md](architectures/aarch64-measured.md) | Syscall and yield times under QEMU, and the cost of proving in the build |
| [architectures/riscv64.md](architectures/riscv64.md) | How far riscv64 boots, its modules, and what it lacks |
| [architectures/platform-state.md](architectures/platform-state.md) | CPU architectures, many cores and GPU, piece by piece, with the state of each |
| [apple/README.md](apple/README.md) | The Apple silicon port and the MacBook Air M5 |

## Limits

- No aarch64 release image, and no aarch64 boot on real hardware is recorded ([status](architectures/aarch64.md#status)).
- An ACPI-only aarch64 boot is refused: the kernel takes its platform from a device tree ([`platform-state.md:125`](architectures/platform-state-aarch64.md#not-on-aarch64 "ACPI-only")).
- riscv64 has no loader, so no boot of it reaches userspace.

## Check it yourself

```
make nonos-mk-arm-esp-run
python3 scripts/check_aarch64_boot.py --self-test
make nonos-mk-riscv-boot-check
git ls-files src/arch/aarch64 | wc -l
```

## See also

- [NONOS 0.9.3 release notes](release/0.9.3.md), [release evidence for 0.9.3](release-evidence/0.9.3/README.md) and [NONOS 0.9.2 release notes](release/0.9.2.md)
- [The NONOS overview](overview/README.md), [Glossary](overview/glossary.md), [Hardware support matrix](hardware/MATRIX.md)
- [README.md](../README.md) at the root of the repository, [SECURITY.md](../SECURITY.md)
