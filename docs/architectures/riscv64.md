# riscv64

What exists of the riscv64 port of NONOS, how far it boots, and what it lacks.

## Status

riscv64 is not supported. The kernel builds and links for riscv64 and boots under QEMU `virt` with OpenSBI through the VM layer to `[NONOS] Core ready`, then stops at its check of the loader, as every kernel QEMU starts without a loader does (C-50). No loader starts it, and it has not run on real hardware. It needs `nonos-arch-preview`, as aarch64 does (`src/lib.rs:28-35`). No page here gives a date for the port.

```
make nonos-mk-riscv-boot-check
```

- `nonos-mk-riscv` builds the kernel for the rustc target `riscv64gc-unknown-none-elf` with `microkernel-core` and `nonos-arch-preview`.
- `nonos-mk-riscv-boot-check` boots it with `-M virt -cpu rv64,zkr=true -m 512 -bios default` and holds the serial log to the markers below, with no trap, panic or fatal line on the way (`scripts/check_riscv64_boot.py`). CI runs it in `ci-build-aarch64.yml`.
- The assembly of the kernel is built for RV64GC with the `lp64d` ABI, the one of the Rust target itself (`c_target`, `build_c_target.rs`).

## How far a boot gets

The serial log after the OpenSBI banner, from the
`riscv64-virt` row of the hardware matrix (QEMU 11.1, `-cpu rv64,zkr=true`;
the row is in `docs/hardware/emulated-matrix.md`, its log is not in the
tree), its
`[BENCH]` lines and the PCI scan left out:

```
[BOOT-ENTROPY] nonce drawn, hardware generator present
[MEM] phys init OK
[NONOS] Microkernel init
[RNG] seeded from: cpu-entropy-instruction (loader seed mixed in, not counted)
[TIMER] Initialized, generic timer freq=10 MHz
[VM] adopted root 0x00000000804F2000
[VM-INIT] kernel half populated entries: 256
[VM-INIT] low half kept: the kernel still runs from the boot identity map
[HEAP] second region 54 MiB
[KSEC] 4/4 sections mapped as declared
[CRYPTO-POST] 4/4 known-answer tests passed
[NONOS] device interrupt routing ready
[NONOS] Core ready
[BOOT-ATTEST] bootloader not checked: no boot-root record or trailer
[ERROR] bootloader not admitted by the check of the kernel; stopping
```

- OpenSBI starts the kernel in S-mode at `0x80200000` with the device tree in a1. The kernel touches no PMP CSR: those are M-mode, those of the firmware itself (`src/arch/riscv64/security/init.rs`).
- The device tree gives RAM, the console UART, the PLIC, the harts and the timebase. Its blob, its reservation block and `/reserved-memory`, which holds the range of OpenSBI itself, go into `BootInfo.reserved` (`src/arch/riscv64/boot/dtb_adapter/`). A tree that cannot be read stops the boot.
- The boot tables map RAM as data, and the image by section: text read and execute, read-only data read only, the rest read and write. They also map the UART and the PLIC (`src/arch/riscv64/mmu/image_map.rs`).
- The entry takes the shared path, as aarch64 does: the bootstrap heap, `KernelHandoff::from_riscv64`, then `microkernel_init` (`src/arch/riscv64/boot/entry.rs`).
- The frame allocator takes the widest RAM region, past the image, with every reserved range out (`init_boot_memory`, `src/arch/riscv64/boot/memory.rs`). There is no low 32-bit DMA pool: no riscv64 device is given DMA.
- The RNG is seeded from the Zkr `seed` CSR, the entropy source of the hart; the `/chosen` `rng-seed` of the tree is mixed in and not counted, and zeroed in the blob once kept (`src/arch/common/boot_entropy.rs`, `src/arch/common/boot_seed.rs`). Without Zkr and with no TPM, the boot refuses by name (`[FATAL] entropy: ...`).
- The VM layer runs on Sv48 tables with the direct map at `DIRECTMAP_BASE`, a page-descriptor backend, and the root and TLB facades. The paging manager adopts the boot root as `read_root` gives it, never decoded as an entry, whose address riscv64 keeps at bit 10 (`src/memory/paging/manager/core/init.rs`; `riscv_kernel_proofs`, `the_vm_layer_adopts_the_boot_root_undecoded`).

The shared code riscv64 needed has a riscv64 branch:
- the saved kernel `Context` of the scheduler, which holds s0 to s11, ra and sp (`src/arch/riscv64/context/kernel.rs`);
- MMIO ordering as RISC-V FENCEs over device input and output and memory reads and writes (`src/arch/riscv64/mmio_order/`, selected in `src/arch/common/mmio_order.rs`);

## What exists

`src/arch/riscv64` holds 217 files and 8608 lines, headers included.

| Module | Size | What it holds |
|---|---|---|
| `abi` ([`src/arch/riscv64/mod.rs:20`](../../src/arch/riscv64/mod.rs#L20 "abi")) | 10 files, 295 lines | the `Riscv64` implementation of `ArchOps` |
| `asm` ([`src/arch/riscv64/mod.rs:21`](../../src/arch/riscv64/mod.rs#L21 "asm")) | 12 files, 508 lines | `start.S`, the trap entry with its register save and restore, user entry and resume, FP save and restore, secondary hart start |
| `boot` ([`src/arch/riscv64/mod.rs:22`](../../src/arch/riscv64/mod.rs#L22 "boot")) | 27 files, 1048 lines | entry, the device tree adapter, the hart id, `BootInfo`, `init`, secondary harts, stacks |
| `context` ([`src/arch/riscv64/mod.rs:24`](../../src/arch/riscv64/mod.rs#L24 "context")) | 15 files, 695 lines | first entry to user mode, saving and resuming user frames, the switch, the saved kernel `Context` of the scheduler |
| `cpu` ([`src/arch/riscv64/mod.rs:25`](../../src/arch/riscv64/mod.rs#L25 "cpu")) | 22 files, 874 lines | CSR access, extension and capability queries, fences, hart and vendor ids, interrupt masking |
| `fpu` ([`src/arch/riscv64/mod.rs:26`](../../src/arch/riscv64/mod.rs#L26 "cpu_random")) | 10 files, 355 lines | lazy floating point state per task |
| `interrupts` ([`src/arch/riscv64/mod.rs:27`](../../src/arch/riscv64/mod.rs#L27 "fpu")) | 18 files, 696 lines | trap causes, the trap frame, handlers, the `stvec` install |
| `mmu` ([`src/arch/riscv64/mod.rs:28`](../../src/arch/riscv64/mod.rs#L28 "interrupts")) | 20 files, 1128 lines | Sv39 and Sv48 tables, `satp`, page attributes, TLB fences |
| `plic` ([`src/arch/riscv64/mod.rs:29`](../../src/arch/riscv64/mod.rs#L29 "mmu")) | 18 files, 687 lines | the PLIC: claim, complete, priorities, per-hart contexts, interrupt handlers including ones bound for capsules |
| `sbi` ([`src/arch/riscv64/mod.rs:30`](../../src/arch/riscv64/mod.rs#L30 "plic")) | 29 files, 1025 lines | SBI calls: base, hart start, stop and suspend, IPIs, remote fences, the timer, the console, reset |
| `security` ([`src/arch/riscv64/mod.rs:31`](../../src/arch/riscv64/mod.rs#L31 "sbi")) | 7 files, 246 lines | control-flow integrity; PMP belongs to the M-mode firmware |
| `timer` ([`src/arch/riscv64/mod.rs:32`](../../src/arch/riscv64/mod.rs#L32 "security")) | 13 files, 445 lines | the CLINT, tick conversion, deadlines, delays |
| `uart` ([`src/arch/riscv64/mod.rs:33`](../../src/arch/riscv64/mod.rs#L33 "timer")) | 10 files, 361 lines | the NS16550 console |

As written, the boot would go like this:

- `_start` takes the hart id in a0 and the device tree in a1 from SBI firmware, and `_riscv64_secondary_start` is the address handed to SBI to start the other harts ([`src/arch/riscv64/asm/start.S:55-63`](../../src/arch/riscv64/asm/start.S#L55-L63 "_riscv64_secondary_start")).
- `init` installs `stvec`, runs the security setup, `init_mmu`, the PLIC when the device tree names one, and the timer, then starts the other harts. A PLIC or timer that does not start stops the boot with a line that names it (`src/arch/riscv64/boot/init.rs`).
- Secondary harts start through SBI `hart_start` ([`src/arch/riscv64/sbi/hart/control.rs:38`](../../src/arch/riscv64/sbi/hart/control.rs#L38 "hart_start")).
- The kernel builds every page table for Sv48, `KERNEL_MMU_MODE`, so the direct map at `DIRECTMAP_BASE`, which Sv39 cannot address, is in reach (`src/arch/riscv64/mmu/mode.rs`).
- `BootInfo` starts from the QEMU `virt` layout: 4 GB of RAM at `0x8000_0000`, the kernel at `0x8020_0000`, the UART at `0x1000_0000`, the CLINT at `0x0200_0000`, no PLIC and one hart (`src/arch/riscv64/boot/info/types.rs`). Those values only open the console: without a device tree the boot stops (`src/arch/riscv64/boot/entry.rs`).

`linker_riscv64.ld` places the image at `0x80200000`, above the 2 MB its comment leaves to the SBI firmware, in three `PT_LOAD` segments, and sets the global pointer for gp-relative addressing (`PHDRS`, `linker_riscv64.ld:9-36`). It defines the `__kernel_text_start` to `__kernel_bss_end` pairs the other two scripts define, which the boot tables and the kernel W^X check read. `userland/riscv64-nonos-user.json` builds capsules for `generic-rv64` with the M, A, F, D and C extensions in its `features` and the `lp64d` ABI ([`userland/riscv64-nonos-user.json:21-23`](../../userland/riscv64-nonos-user.json#L21-L23 "lp64d")).

Seven extraction crates lower small riscv64 functions to Lean, among them `riscv64_boot_hart_id_store`, `riscv64_cpu_caps_query`, `riscv64_cpu_extensions_query` and `riscv64_sbi_extensions_extension` ([`verification/extraction/crates.json:3037-3092`](../../verification/extraction/crates.json#L3037-L3092 "riscv64_sbi_extensions_extension")), each with a refinement module in `verification/extraction/lean/NonosExtraction/`. They reason about those functions in Lean; they do not make the port build.

## What the shared code answers on riscv64

Three facades in `src/arch` have a riscv64 branch:

- `time_counter_hz` answers the timebase the device tree gives (`src/arch/time_counter.rs`).
- `random_u64` reads the Zkr `seed` CSR (`src/arch/cpu_random/read.rs`).
- `init_broker_irq_routing`, which installs the routes that carry device interrupts for the [hardware broker](../overview/glossary-hardware-broker.md#hardware-broker), installs none and answers success when the boot started the PLIC; each line is enabled when its device is claimed (`src/arch/init_broker_irq_routing.rs`).

The rest have none, so riscv64 gets the fallback of each one:

- `unix_timestamp` answers `None`, so there is no wall clock before the network (`src/arch/wall_clock.rs`).
- `send_ipi` answers an error (`src/arch/interrupt_controller/ipi.rs`).
- Port I/O compiles its `backend` from `unsupported.rs` (`src/arch/port_io/mod.rs`).
- `set_user_tls` reports failure: riscv64 returns `tp` from its trap frame, which a bare register write would not survive (`src/arch/context/tls.rs`).

## Not on riscv64

- A loader, so no boot passes the kernel check of the loader or reaches userspace.
- An image: the Nix image build makes the x86_64 kernel and loader only.
- riscv64 branches for the four facades above.
- A run on real hardware.

[aarch64](aarch64.md) shows how far the same steps took that port.

## See also

- [Architectures](README.md)
- [aarch64](aarch64.md)
- [x86_64](x86_64.md)
- [Boot handoff](../kernel/boot-handoff.md)
- [Contributing](../contributing/README.md)
