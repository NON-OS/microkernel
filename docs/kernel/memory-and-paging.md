# Memory and paging

Where things live in the virtual address space of the NONOS kernel, how page tables are built and changed, which hardware protections the kernel turns on, and how it copies to and from user memory.

## Address layout

NONOS on x86_64 uses four-level paging with 48-bit canonical addresses. The user half ends at `CANONICAL_LOW_MAX` and the kernel half starts at `CANONICAL_HIGH_MIN` (`src/memory/layout/constants/canonical.rs:17-21`). The kernel is a static image: the target file passes `-no-pie` to `ld.lld` (`x86_64-nonos.json:28`). The linker script places `__kernel_image_start` at `0xFFFFFFFF80000000` (`linker.ld:18-19`).

| Region | Constant | Start | Size |
|---|---|---|---|
| User space | `USER_TOP` (`src/memory/layout/constants/canonical.rs:21`) | `0x0` | 128 TiB |
| [Directmap](../overview/glossary-claim-epoch.md#directmap) of physical memory | `DIRECTMAP_BASE` (`src/memory/layout/constants/regions.rs:30-31`) | `0xFFFF_8000_0000_0000` | 256 GiB |
| Kernel heap window, unused | `KHEAP_BASE` (`src/memory/layout/constants/regions.rs:33-34`) | `0xFFFF_FF00_0000_0000` | 256 MiB |
| Device registers | `MMIO_BASE` (`src/memory/layout/constants/mmio.rs:17-18`) | `0xFFFF_FF30_0000_0000` | 512 MiB |
| Kernel virtual ranges (vmap) | `VMAP_BASE` (`src/memory/layout/constants/mmio.rs:19-20`) | `0xFFFF_FF50_0000_0000` | 256 MiB |
| DMA buffers | `DMA_BASE` (`src/memory/layout/constants/mmio.rs:21-22`) | `0xFFFF_FF60_0000_0000` | 256 MiB |
| Secondary CPU stacks | `PERCPU_STACKS_BASE` (`src/memory/layout/constants/percpu.rs:19`) | `0xFFFF_FFD0_0000_0000` | 64 KiB per CPU |
| Kernel image | `KERNEL_BASE` (`src/memory/layout/constants/canonical.rs:19`) | `0xFFFF_FFFF_8000_0000` | text and data, 32 MiB windows each |

The device register window is where `map_device_memory` hands out uncached mappings, starting from `MMIO_BASE` (`src/memory/mmio/manager/core/types.rs:35`). The text and data window sizes are `KTEXT_SIZE` and `KDATA_SIZE` (`src/memory/layout/constants/sections.rs:22-25`).

A process sees a user half of its own and the shared kernel half. The ELF loader places a position-independent [capsule](../overview/glossary-boot-root-record.md#capsule) image at `DEFAULT_PIE_BASE`, `0x40_0000`, plus a random page-aligned offset below `EXEC_RANDOMIZATION_RANGE`, 1 GiB, drawn by `randomize_base` for each load; an image that is not position independent gets the base `0x40_0000` with no offset (`src/elf/loader/core/loader/base_addr.rs:22-28`, `src/elf/aslr/manager/constants.rs:20`, `src/elf/aslr/manager/randomize.rs:28-34`). The 2 MiB user stack ends at `USER_STACK_BASE`, `0x0000_7FFF_FFFF_0000` (`src/process/userspace/constants.rs:34-36`), and `allocate_user_stack` leaves the page below it unmapped as a guard (`src/kernel_core/process_spawn/user_stack.rs:54-88`). Anonymous `MkMmap` ranges come from `USER_MMAP_BASE`, `0x8000_0000`, up to `0x7000_0000_0000` (`src/process/mmap_va/types.rs:29-30`). Process creation is on [processes and spawn](processes-and-spawn.md).

## How the page tables come to be

The bootloader builds the first tables. The directmap maps the first 256 GiB of physical memory with `PTE_NX` set, in 1 GiB leaves where the CPU has them and 2 MiB leaves otherwise (`nonos-bootloader/src/paging/map_directmap.rs:24-37`). The kernel reaches page tables, user frames and the handoff through it. See [boot handoff](boot-handoff.md) for the identity window the loader adds.

`init_unified_vm` takes over from there (`src/memory/unified/init/run.rs:39-124`). In order, it:

1. starts the paging manager on the live CR3;
2. refuses to go on if the kernel half of the PML4, entries 256 to 511, is empty;
3. allocates and frees one frame to prove the frame allocator works;
4. starts the page allocator for kernel virtual ranges;
5. maps the local APIC registers uncached in the kernel half, so they stay reachable;
6. once the kernel half holds at least the directmap and the kernel image, calls `clear_low_half`, which zeroes PML4 entries 0 to 255 and reloads CR3 (`src/arch/x86_64/paging/clear_low_half.rs:46-62`).

From then on the kernel runs only from the upper half. Every new address space copies entries 256 to 511 from the table of the kernel with `clone_kernel_half_into` (`src/memory/paging/manager/address_space/clone.rs:35-50`), so no process inherits a low mapping by accident. A failure in any step is a [boot stop](../overview/glossary-amnesic-boot.md#boot-stop) with `memory: init_unified_vm failed`.

Pages are 4 KiB, with `HUGE_PAGE_2M` and `HUGE_PAGE_1G` leaves possible (`src/memory/layout/constants/page.rs:17-21`). One low mapping comes back for a while: the trampoline that starts each [application processor](../overview/glossary-amnesic-boot.md#application-processor) (AP). `install` maps the 16 pages at physical `0x8000` read and execute while the other CPUs start, and `remove` unmaps them and clears the low half again (`src/smp/init/ap_identity.rs:40-71`).

When a mapping changes, every CPU that may still cache the old translation has to drop it. That is the [TLB shootdown](../overview/glossary-stark-proof.md#tlb-shootdown), described with the rest of the multi-CPU machinery on [scheduler and SMP](scheduler-and-smp.md).

## W^X

The paging manager of the kernel refuses a mapping that is writable and executable at once. `map_page` returns `WXViolation` for such a request (`src/memory/paging/manager/mapping/map.rs:45-47`), and a protection change is checked the same way with `is_wx_violation` (`src/memory/paging/manager/protection/update.rs:37-38`).

One mapping never passes through that check: the identity window of the loader over the first 64 GiB, which `map_identity_low` builds writable and without the NX bit (`nonos-bootloader/src/paging/map_identity.rs:39-46`). It is live from the jump until `clear_low_half` removes it, so the first stages of the kernel run with that window writable and executable.

The kernel image has three load segments in the linker script `PHDRS`: text read and execute, read-only data, and data read and write (`linker.ld:11-15`). `report_kernel_sections` compares the live mappings with the four entries `kernel_sections` returns, text, read-only data, data and bss (`src/memory/layout/manager/state.rs:49-80`), and prints `[KSEC] 4/4 sections mapped as declared`, or names the first page that differs in each section that does not and ends with `WARNING W^X not held` (`src/kernel_core/init/entry/report_sections.rs:33-51`). It reports and does not stop the boot.

## CPU protections

`init_vm_and_protection` turns the ring 0 restrictions on once the final tables exist. `apply` refuses a CPU without execute-never, then enables SMEP, SMAP and UMIP where CPUID reports them, sets EFER.NXE and CR0.WP, and reads every one back (`src/memory/mmu/mmu/protect/apply.rs:26-44`). On a CPU without NX, `init_mmu` fails and the boot stops with `memory: init_mmu failed` (`src/kernel_core/init/entry/init_vm_and_protection.rs:41-43`). With SMAP live, `clear_alignment_check` clears EFLAGS.AC, since SMAP is not enforced while AC is set (`src/memory/mmu/mmu/protect/cr4.rs:46-49`).

`report` prints the result as one line on the [serial console](../overview/glossary-rollback-index.md#serial-console) (`src/memory/mmu/mmu/protect/report.rs:25-43`):

```text
[CPU-PROT] smep=1 smap=1 umip=1 nx=1 wp=1
```

Any zero other than UMIP adds `[CPU-PROT] WARNING kernel is not fully protected from user pages`. Each secondary CPU applies the same bits itself, and `finish` keeps it from running user code if it ended up weaker than the boot CPU (`src/smp/ap/user_setup.rs:46-59`).

On aarch64 the same properties come from the PXN, UXN and AP bits in each descriptor. PAN is not enabled, and `report_el1_protection` says so on the console (`src/kernel_core/init/entry/init_vm_and_protection.rs:84-89`).

## Stack guards

Each fault stack of the boot CPU is a `GuardedStack` with a 4096-byte `GUARD_BYTES` page below it (`src/arch/x86_64/gdt/guarded_stack.rs:27-34`). Once paging is up, `arm_stack_guards` unmaps those pages and prints `[STACK-GUARD] bsp armed n/m`, with a warning when not every guard was taken out (`src/kernel_core/init/entry/init_vm_and_protection.rs:59-73`). Each secondary CPU arms its own with `arm_ap_guards` and prints no count (`src/smp/ap/bring_up.rs:55-56`).

The 64 KiB kernel stacks of secondary CPUs are mapped back to back by `allocate`, with no unmapped page between them (`src/smp/init/stack.rs:25-35`). An overflow there runs into the stack of the next CPU.

The 32 KiB kernel stack of each process, the one its system calls run on, has no guard page either. `allocate_kernel_stack` takes it from the page allocator, which keeps no unmapped page between the ranges it hands out (`src/kernel_core/process_spawn/kernel_stack.rs:44-56`).

## KASLR

There is no kernel address randomisation in this release. The image is static at `0xFFFFFFFF80000000`. The slide code exists, with `MIN_SLIDE` 256 MiB and `MAX_SLIDE` 2 GiB (`src/memory/kaslr/constants.rs:24-28`), but nothing calls `randomize_layout_from_kaslr` (`src/memory/layout/manager/kaslr_ops.rs:121-129`), so no kernel region moves. Capsule images in user space do get a random base, as described under the address layout above. On a CPU without RDRAND, `random_offset` steps a fixed sequence instead, so that base repeats from boot to boot (`src/elf/aslr/manager/entropy.rs:28-39`). A capsule stack and its `MkMmap` ranges are not randomised: they start at the fixed addresses given above.

What does run is the per-boot nonce. `init_boot_entropy` is the first stage of kernel init and calls `seed_boot_nonce` (`src/kernel_core/init/entry/init_boot_entropy.rs:32-47`). `collect_entropy` mixes cycle-counter jitter with RDRAND and RDSEED where the CPU has them (`src/memory/kaslr/manager/entropy.rs:35-65`). The serial line says `[BOOT-ENTROPY] nonce drawn, hardware generator present` or `absent`. Little reads the nonce in this release. The physical allocator `derive_seed` turns it into `random_seed` (`src/memory/phys/allocator/random.rs:19-25`), a field no allocation path reads. `create_proof` mixes it into the `memory::proof` audit records that the interrupt controller setup writes (`src/memory/proof/manager/proof.rs:25-28`). The stack-canary code in `memory::hardening` also reads it in `generate_stack_canary`, but nothing on the boot path calls that code (`src/memory/hardening/manager/init.rs:72-81`). The compiler adds no stack canaries either: neither `x86_64-nonos.json` nor `.cargo/config.toml` asks for a stack protector.

## Kernel heap

The global allocator is `KERNEL_HEAP`, a `SecureHeapAllocator` around a linked-list heap (`src/memory/heap/manager/globals.rs:24-25`). It is set up early by `init_bootstrap` over a static `BOOTSTRAP_HEAP_SIZE` of 64 MiB in the kernel `.bss` (`src/memory/heap/constants.rs:30`, `src/boot/main/core_init/cpu_tables.rs:43`).

That bootstrap heap is the only heap for the whole run. The `KHEAP_BASE` window would be mapped by `init`, but `init` returns early because the bootstrap heap already set `KERNEL_HEAP` up (`src/memory/heap/manager/init.rs:26-29`). The shutdown wipe therefore erases the range `extent` reports, not the layout window (`src/security/hardening/memory_sanitization/shutdown_wipe.rs:70-77`).

Every allocation carries a header with the magic `ALLOCATION_MAGIC`, `0xDEADBEEF`, and an 8-byte trailing canary `CANARY_VALUE`, `0xDEADBEEFCAFEBABE` (`src/memory/heap/constants.rs:18-19`). Memory is zeroed on allocation and on free while `HEAP_ZERO_ON_ALLOC` and `HEAP_ZERO_ON_FREE` hold, which is the default (`src/memory/heap/manager/globals.rs:27-28`). On free, a bad header or a changed `canary_value` prints a `[HEAP-GUARD]` line and the block is not returned to the heap (`src/memory/heap/types/dealloc_impl.rs:44-64`). An allocation the heap cannot satisfy ends in `handle_oom`, which halts the CPU that asked; see [panic and boot stop](panic-and-boot-stop.md).

## Copying to and from user memory

`copy_from_user` and `copy_to_user` never dereference the user address. They run inside `run_without_interrupts`, validate the range, and move the bytes through the directmap (`src/usercopy/copy.rs:27-39`).

- `check_range` refuses a null address, a length over `MAX_COPY_SIZE` (64 MiB), an overflowing range and anything past `0x7FFF_FFFF_FFFF` (`src/usercopy/policy.rs:25-50`).
- Every page is walked in the live tables. `translate_read` needs a present user page, and `translate_write` also needs it writable (`src/usercopy/walk/access.rs:29-46`).
- `copy_from_user_directmap` copies from the physical frame through the directmap, page by page, 4 KiB, 2 MiB or 1 GiB leaves alike (`src/usercopy/direct.rs:25-44`).
- A long copy answers [TLB shootdowns](../overview/glossary-stark-proof.md#tlb-shootdown) every `SERVE_UNIT`, 64 KiB (`src/smp/serve.rs:48`).

This is also why SMAP is safe to turn on: the kernel reaches user memory only through the directmap, which has no user bit, so a supervisor access to a user page never happens, as the note before the `init_mmu` call records (`src/kernel_core/init/entry/init_vm_and_protection.rs:33-41`). The range check, the `policy` module, is compiled into the `kernel_proofs` [proof crate](../overview/glossary-peer-list.md#proof-crate) (`userland/kernel_proofs/src/usercopy/mod.rs:17-22`), which passes its 388 tests on this commit.

## Limits

- The kernel image sits at the same address on every boot. Only capsule images get a random base.
- The 64 KiB stacks of secondary CPUs and the 32 KiB kernel stack of each process have no guard page, so an overflow there runs into the next stack.
- The kernel heap is the fixed 64 MiB bootstrap heap. An allocation it cannot satisfy halts the CPU that asked.
- Kernel functions carry no stack canaries.
- Until `clear_low_half` runs, the identity window of the loader is writable and executable.

## See also

- [Frame allocator](frame-allocator.md)
- [Boot handoff](boot-handoff.md)
- [Scheduler and SMP](scheduler-and-smp.md)
- [Hardware broker](hardware-broker.md)
- [IOMMU](iommu.md)
- [Capsule isolation](../security/capsule-isolation.md)
- [Protections and limits](../security/protections-and-limits.md)
