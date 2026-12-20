# Architectures

Which CPU architectures NONOS runs on, how complete each port is, and how a port plugs into the kernel.

## Support level

| Architecture | Support | In short |
|---|---|---|
| [x86_64](x86_64.md) | Supported | The release target: a UEFI loader, every [build profile](../overview/glossary-boot-root-record.md#profile), the CI boot check, and one hardware report. |
| [aarch64](aarch64.md) | Preview | Builds only with `nonos-arch-preview`; CI builds it and boot-tests it under QEMU `virt`, where the NONOS loader boots it under edk2 or U-Boot into userspace and the capsules init starts. No release image, and no real hardware tested. |
| [riscv64](riscv64.md) | Not supported | Builds and boots under QEMU `virt` with OpenSBI to `[NONOS] Core ready`, then stops at the loader check, as a kernel QEMU starts without a loader does (`make nonos-mk-riscv-boot-check`). |

A kernel for any architecture other than x86_64 stops at `compile_error!` unless the `nonos-arch-preview` feature is on, so a release cannot ship another architecture by accident (`src/lib.rs:28-35`).

## What each port has

| | x86_64 | aarch64 | riscv64 |
|---|---|---|---|
| backend (`git ls-files`, 2026-12-14) | `src/arch/x86_64/`, 1057 files | `src/arch/aarch64/`, 739 files | `src/arch/riscv64/`, 218 files |
| kernel target file | `x86_64-nonos.json` | `aarch64-nonos.json` | none |
| linker script | `linker.ld` | `linker_aarch64.ld` | `linker_riscv64.ld` |
| [capsule](../overview/glossary-boot-root-record.md#capsule) target file | `userland/x86_64-nonos-user.json` | `userland/aarch64-nonos-user.json` | `userland/riscv64-nonos-user.json` |
| loader | `nonos-bootloader`, a UEFI application | `nonos-bootloader` built for `aarch64-unknown-uefi` (`make nonos-mk-arm-bootloader`); on Apple silicon, `nonos-apple-stage1` | none |
| how it boots | UEFI firmware runs the loader | under QEMU `virt`, edk2 or U-Boot runs the loader, or QEMU loads the kernel ELF | QEMU with OpenSBI, to the loader check |
| CI | build, boot check, boot matrix | build, the driver capsules, and fourteen boot cells (`ci-boot-aarch64.yml`) | build and boot check (`ci-build-aarch64.yml`) |

The file counts include the assembly of each backend. In lines, headers included, the three backends hold 60015, 41910 and 9532 (2026-12-14).

## How a port plugs in

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
classDiagram
    class ArchOps
    class X86_64
    class Aarch64
    class Riscv64
    ArchOps <|.. X86_64
    ArchOps <|.. Aarch64
    ArchOps <|.. Riscv64
```

Shared kernel code reaches the CPU in two ways.

The first is the `ArchOps` trait: eight primitives every backend implements, `halt`, `enable_interrupts`, `disable_interrupts`, `interrupts_enabled`, `current_cpu_id`, `read_time_counter`, `flush_tlb_one` and `switch_address_space` ([`src/arch/abi.rs:85-86`](../../src/arch/abi.rs#L85-L86 "switch_address_space")). `Arch` is a type alias that names `X86_64`, `Aarch64` or `Riscv64` by target architecture ([`src/arch/mod.rs:104-109`](../../src/arch/mod.rs#L104-L109 "X86_64")). A backend that cannot implement a primitive is meant to have no `ArchOps` impl at all, so the build fails instead of running a wrong answer ([`src/arch/abi.rs:36-41`](../../src/arch/abi.rs#L36-L41 "ArchOps")).

The second is a set of small modules in `src/arch` with one branch per architecture and a fallback for the rest. `time_counter_hz` answers 0 where the platform cannot say how fast its counter runs ([`src/arch/time_counter.rs:39-52`](../../src/arch/time_counter.rs#L39-L52 "time_counter_hz")), and `send_ipi` answers an error on an architecture with no interrupt controller backend ([`src/arch/interrupt_controller/ipi.rs:28-38`](../../src/arch/interrupt_controller/ipi.rs#L28-L38 "send_ipi")). Each backend tree is compiled only for its own target (`riscv64`, [`src/arch/mod.rs:22-29`](../../src/arch/mod.rs#L22-L29 "cache_flush")) and its names are re-exported one level up (`riscv64`, [`src/arch/mod.rs:60-65`](../../src/arch/mod.rs#L60-L65 "riscv64")).

The build picks the rest by architecture:

- `build.rs` chooses the linker script in `script_name` ([`build.rs:288-295`](../../build.rs#L288-L295 "script_name")).
- `user_target` picks the capsule target that matches the kernel and panics when `NONOS_USER_TARGET` names another architecture, because the kernel would load binaries its CPU cannot run ([`build.rs:520-532`](../../build.rs#L520-L532 "user_target")).
- The static checks count `cfg(target_arch` sites outside `src/arch` into `cfg_count` and fail when the count grows past its [baseline](../overview/glossary-amnesic-boot.md#baseline) ([`nonos-ci/run-static-checks.sh:60-61`](../../nonos-ci/run-static-checks.sh#L60-L61 "cfg_count")). At this commit it already has: 234 against 116, as [Code style](../contributing/code-style.md) says.

## Starting work on a port

Read the page for the port first. [What is missing](aarch64.md#what-is-missing) for aarch64 and [what it lacks](riscv64.md#not-on-riscv64) for riscv64 are both read from the code. No page here gives a date for either port. [Contributing](../contributing/README.md) and [Review](../contributing/review.md) describe how a change gets in.

## See also

- [x86_64](x86_64.md)
- [aarch64](aarch64.md)
- [aarch64: measured](aarch64-measured.md)
- [riscv64](riscv64.md)
- [Platform state: CPU architectures, many cores, GPU](platform-state.md)
- [Boot handoff](../kernel/boot-handoff.md)
- [Memory and paging](../kernel/memory-and-paging.md)
- [Code style](../contributing/code-style.md)
