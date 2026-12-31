# Memory and paging

Where things live in the NONOS kernel virtual address space, how page tables are built and changed, which hardware protections the kernel turns on, and how it copies to and from user memory.

## Address layout

NONOS on x86_64 uses four-level paging with 48-bit canonical addresses. The user half ends at `CANONICAL_LOW_MAX` and the kernel half starts at `CANONICAL_HIGH_MIN` ([`src/memory/layout/constants/canonical.rs:18-21`](../../src/memory/layout/constants/canonical.rs#L18-L21 "CANONICAL_HIGH_MIN")). The kernel is a static image: the target file passes `-no-pie` to `ld.lld` (`x86_64-nonos.json:28`). The linker script places `__kernel_image_start` at `0xFFFFFFFF80000000` (`linker.ld:18-19`).

| Region | Constant | Start | Size |
|---|---|---|---|
| User space | `USER_TOP` ([`src/memory/layout/constants/canonical.rs:21`](../../src/memory/layout/constants/canonical.rs#L21 "USER_TOP")) | `0x0` | 128 TiB |
| [Directmap](../overview/glossary-claim-epoch.md#directmap) of physical memory | `DIRECTMAP_BASE` ([`src/memory/layout/constants/regions.rs:30-31`](../../src/memory/layout/constants/regions.rs#L30-L31 "DIRECTMAP_BASE")) | `0xFFFF_8000_0000_0000` | 256 GiB |
| Kernel heap window, not used by the heap | `KHEAP_BASE` ([`src/memory/layout/constants/regions.rs:45-46`](../../src/memory/layout/constants/regions.rs#L45-L46 "KHEAP_BASE")) | `0xFFFF_FF00_0000_0000` | 256 MiB |
| Device registers | `MMIO_BASE` ([`src/memory/layout/constants/mmio.rs:17-18`](../../src/memory/layout/constants/mmio.rs#L17-L18 "MMIO_BASE")) | `0xFFFF_FF30_0000_0000` | 512 MiB |
| Kernel virtual ranges (vmap) | `VMAP_BASE` ([`src/memory/layout/constants/mmio.rs:19-20`](../../src/memory/layout/constants/mmio.rs#L19-L20 "VMAP_BASE")) | `0xFFFF_FF50_0000_0000` | 256 MiB |
| DMA buffers | `DMA_BASE` ([`src/memory/layout/constants/mmio.rs:21-22`](../../src/memory/layout/constants/mmio.rs#L21-L22 "DMA_BASE")) | `0xFFFF_FF60_0000_0000` | 256 MiB |
| Secondary CPU stacks | `PERCPU_STACKS_BASE` ([`src/memory/layout/constants/percpu.rs:19`](../../src/memory/layout/constants/percpu.rs#L19 "PERCPU_STACKS_BASE")) | `0xFFFF_FFD0_0000_0000` | 64 KiB per CPU |
| Kernel image | `KERNEL_BASE` ([`src/memory/layout/constants/canonical.rs:19`](../../src/memory/layout/constants/canonical.rs#L19 "KERNEL_BASE")) | `0xFFFF_FFFF_8000_0000` | text and data, 32 MiB windows each |

The device register window is where `map_device_memory` hands out uncached mappings, starting from `MMIO_BASE` ([`src/memory/mmio/manager/api.rs:44`](../../src/memory/mmio/manager/api.rs#L44 "map_device_memory"), [`src/memory/mmio/manager/core/init.rs:29`](../../src/memory/mmio/manager/core/init.rs#L29 "MMIO_BASE")). The text and data window sizes are `KTEXT_SIZE` and `KDATA_SIZE` ([`src/memory/layout/constants/sections.rs:23`](../../src/memory/layout/constants/sections.rs#L23 "KTEXT_SIZE"), [`src/memory/layout/constants/sections.rs:25`](../../src/memory/layout/constants/sections.rs#L25 "KDATA_SIZE")).

A process sees a user half of its own and the shared kernel half. The ELF loader places a position-independent [capsule](../overview/glossary-boot-root-record.md#capsule) image at `DEFAULT_PIE_BASE`, `0x40_0000`, plus a random page-aligned offset below `EXEC_RANDOMIZATION_RANGE`, 1 GiB, drawn by `randomize_base` for each load; an image that is not position independent gets the base `0x40_0000` with no offset ([`src/elf/aslr/manager/randomize.rs:31-37`](../../src/elf/aslr/manager/randomize.rs#L31-L37 "randomize_base"), [`src/elf/aslr/manager/constants.rs:20`](../../src/elf/aslr/manager/constants.rs#L20 "EXEC_RANDOMIZATION_RANGE")). The 2 MiB user stack ends at `USER_STACK_BASE`, `0x0000_7FFF_FFFF_0000` ([`src/process/userspace/constants.rs:37-39`](../../src/process/userspace/constants.rs#L37-L39 "USER_STACK_BASE")), and `allocate_user_stack` leaves the page below it unmapped as a guard ([`src/kernel_core/process_spawn/user_stack.rs:54-88`](../../src/kernel_core/process_spawn/user_stack.rs#L54-L88 "allocate_user_stack")). Anonymous `MkMmap` ranges come from `USER_MMAP_BASE`, `0x8000_0000`, up to `0x7000_0000_0000` ([`src/process/mmap_va/types.rs:29-30`](../../src/process/mmap_va/types.rs#L29-L30 "USER_MMAP_BASE")). Process creation is on [processes and spawn](processes-and-spawn.md).

## How the page tables come to be

The bootloader builds the first tables. The directmap maps the first 256 GiB of physical memory with `PTE_NX` set, in 1 GiB leaves where the CPU has them and 2 MiB leaves otherwise ([`nonos-bootloader/src/paging/map_directmap.rs:19-32`](../../nonos-bootloader/src/paging/map_directmap.rs#L19-L32 "PTE_NX")). The kernel reaches page tables, user frames and the handoff through it. See [boot handoff](boot-handoff.md) for the identity window the loader adds.

`init_unified_vm` takes over from there ([`src/memory/unified/init/run.rs:37-117`](../../src/memory/unified/init/run.rs#L37-L117 "init_unified_vm")). In order, it:

1. starts the paging manager on the live CR3;
2. refuses to go on if the kernel half of the PML4, entries 256 to 511, is empty;
3. allocates and frees one frame to prove the frame allocator works;
4. maps the local APIC registers uncached in the kernel half, so they stay reachable;
5. once the kernel half holds at least the directmap and the kernel image, calls `clear_low_half`, which zeroes PML4 entries 0 to 255 and reloads CR3 ([`src/arch/x86_64/paging/clear_low_half.rs:46-62`](../../src/arch/x86_64/paging/clear_low_half.rs#L46-L62 "clear_low_half")).

From then on the kernel runs only from the upper half. Every new address space copies entries 256 to 511 from the kernel table with `clone_kernel_half_into` ([`src/memory/paging/manager/address_space/clone.rs:43-58`](../../src/memory/paging/manager/address_space/clone.rs#L43-L58 "clone_kernel_half_into")), so no process inherits a low mapping by accident. A failure in any step is a [boot stop](../overview/glossary-amnesic-boot.md#boot-stop) with `memory: init_unified_vm failed`. Next, `init_heap_region` adds the second heap region and builds the free lists of the buddy allocator for kernel virtual ranges ([`src/kernel_core/init/entry/init_heap_region.rs:22-38`](../../src/kernel_core/init/entry/init_heap_region.rs#L22-L38 "init_heap_region")).

Pages are 4 KiB, with `HUGE_PAGE_2M` and `HUGE_PAGE_1G` leaves possible ([`src/memory/layout/constants/page.rs:21`](../../src/memory/layout/constants/page.rs#L21 "HUGE_PAGE_1G")). One low mapping comes back for a while: the trampoline that starts each [application processor](../overview/glossary-amnesic-boot.md#application-processor) (AP). `install` maps the 16 pages at physical `0x8000` read and execute while the other CPUs start, and `remove` unmaps them and clears the low half again ([`src/smp/init/ap_identity.rs:67-71`](../../src/smp/init/ap_identity.rs#L67-L71 "remove")).

When a mapping changes, every CPU that may still cache the old translation has to drop it. That is the [TLB shootdown](../overview/glossary-stark-proof.md#tlb-shootdown), described with the rest of the multi-CPU machinery on [scheduler and SMP](scheduler-and-smp.md).

## W^X

The kernel paging manager refuses a mapping that is writable and executable at once. `map_page` returns `WXViolation` for such a request ([`src/memory/paging/manager/mapping/map.rs:79`](../../src/memory/paging/manager/mapping/map.rs#L79 "WXViolation")), and a protection change is checked the same way with `is_wx_violation` ([`src/memory/paging/manager/protection/update.rs:37-38`](../../src/memory/paging/manager/protection/update.rs#L37-L38 "is_wx_violation")).

The loader hands over tables that hold to the same rule but for one range. `hold_wx` takes the write bit from the pages of every read-only segment of the kernel image in the directmap and in the identity window, so its code and constants have no writable alias, and splits the large pages around them (`nonos-bootloader/src/paging/hold_wx.rs`, `nonos-bootloader/src/paging/narrow.rs`). The identity window over the first 64 GiB is writable and not executable (`nonos-bootloader/src/paging/map_identity.rs`), except for the image of the loader itself, which runs there across the CR3 write and stays writable and executable until `clear_low_half` removes the window. An image linked low, which runs in that window, keeps it executable as a whole, and the loader leaves the `WX` and `NXE` handoff bits clear for it.

The kernel image has three load segments in the `PHDRS` of the linker script: text read and execute, read-only data, and data read and write (`linker.ld:11-15`). `report_kernel_sections` compares the live mappings with the four entries `kernel_sections` returns, text, read-only data, data and bss ([`src/memory/layout/manager/state.rs:47-78`](../../src/memory/layout/manager/state.rs#L47-L78 "kernel_sections")), and prints `[KSEC] 4/4 sections mapped as declared`, or names the first page that differs in each section that does not and ends with `WARNING W^X not held` ([`src/kernel_core/init/entry/report_sections.rs:33-51`](../../src/kernel_core/init/entry/report_sections.rs#L33-L51 "kernel_sections")). It reports and does not stop the boot.

## CPU protections

`init_vm_and_protection` turns the ring 0 restrictions on once the final tables exist. `apply` refuses a CPU without execute-never, then enables SMEP, SMAP, UMIP and PGE where CPUID reports them, sets EFER.NXE and CR0.WP, and reads every one back ([`src/memory/mmu/mmu/protect/apply.rs:26-44`](../../src/memory/mmu/mmu/protect/apply.rs#L26-L44 "apply")). On a CPU without NX, `init_mmu` fails and the boot stops with `memory: init_mmu failed` ([`src/kernel_core/init/entry/init_vm_and_protection.rs:40-42`](../../src/kernel_core/init/entry/init_vm_and_protection.rs#L40-L42 "init_mmu")). With SMAP live, `clear_alignment_check` clears EFLAGS.AC, since SMAP is not enforced while AC is set ([`src/memory/mmu/mmu/protect/cr4.rs:80-83`](../../src/memory/mmu/mmu/protect/cr4.rs#L80-L83 "clear_alignment_check")).

`report` prints the result as one line on the [serial console](../overview/glossary-rollback-index.md#serial-console) ([`src/memory/mmu/mmu/protect/report.rs:25-38`](../../src/memory/mmu/mmu/protect/report.rs#L25-L38 "report")):

```text
[CPU-PROT] smep=1 smap=1 umip=1 nx=1 wp=1 pge=1
```

A zero for SMEP, SMAP, NX or WP adds `[CPU-PROT] WARNING kernel is not fully protected from user pages` ([`src/memory/mmu/types/protection.rs:53-54`](../../src/memory/mmu/types/protection.rs#L53-L54 "is_fully_protected")). Each secondary CPU applies the same bits itself, and `finish` keeps it from running user code if it ended up weaker than the boot CPU ([`src/smp/ap/user_setup.rs:48-61`](../../src/smp/ap/user_setup.rs#L48-L61 "finish")).

On aarch64 the same properties come from the PXN, UXN and AP bits in each descriptor. PAN, the counterpart of SMAP, is set on every CPU that has it ([`src/arch/aarch64/security/pan.rs:38`](../../src/arch/aarch64/security/pan.rs#L38 "init_pan")), and `report_el1_protection` prints `pan=on`, or `pan=absent` on a CPU without it ([`src/kernel_core/init/entry/init_vm_and_protection.rs:99-104`](../../src/kernel_core/init/entry/init_vm_and_protection.rs#L99-L104 "report_el1_protection")).

## Stack guards

Each fault stack of the boot CPU is a `GuardedStack` with a 4096-byte `GUARD_BYTES` page below it ([`src/arch/x86_64/gdt/guarded_stack.rs:27-34`](../../src/arch/x86_64/gdt/guarded_stack.rs#L27-L34 "GUARD_BYTES")). Once paging is up, `arm_stack_guards` unmaps those pages and prints `[STACK-GUARD] bsp armed n/m`, with a warning when not every guard was taken out ([`src/kernel_core/init/entry/init_vm_and_protection.rs:76-90`](../../src/kernel_core/init/entry/init_vm_and_protection.rs#L76-L90 "arm_stack_guards")). Each secondary CPU arms its own with `arm_ap_guards` and prints no count ([`src/arch/x86_64/gdt/guard_api.rs:40-41`](../../src/arch/x86_64/gdt/guard_api.rs#L40-L41 "arm_ap_guards")).

The 64 KiB kernel stacks of secondary CPUs are mapped back to back by `allocate`, with no unmapped page between them ([`src/smp/init/stack.rs:25-35`](../../src/smp/init/stack.rs#L25-L35 "allocate")).

The 32 KiB kernel stack of each process, the one its system calls run on, has an unmapped guard page below it on x86_64. `allocate_kernel_stack` takes it from `allocate_guarded`, which maps the pages above one page it leaves unmapped, and refuses the stack if that guard page reads as mapped ([`src/kernel_core/process_spawn/kernel_stack.rs:86-104`](../../src/kernel_core/process_spawn/kernel_stack.rs#L86-L104 "allocate_guarded"), [`src/memory/buddy_alloc/allocator/api/guarded.rs:44-47`](../../src/memory/buddy_alloc/allocator/api/guarded.rs#L44-L47 "PAGE_SIZE")). On aarch64 the stack is a slot of the stack window, with 32 KiB below it never mapped ([`src/kernel_core/process_spawn/kernel_stack.rs:65-67`](../../src/kernel_core/process_spawn/kernel_stack.rs#L65-L67 "alloc_thread_stack")).

## KASLR

There is no kernel address randomisation in this release. The image is static at `0xFFFFFFFF80000000`. The slide code exists, with `MIN_SLIDE` 256 MiB and `MAX_SLIDE` 2 GiB ([`src/memory/kaslr/constants.rs:25-28`](../../src/memory/kaslr/constants.rs#L25-L28 "MAX_SLIDE")), but nothing calls `randomize_layout_from_kaslr` ([`src/memory/layout/manager/kaslr_ops.rs:81-89`](../../src/memory/layout/manager/kaslr_ops.rs#L81-L89 "randomize_layout_from_kaslr")), so no kernel region moves. Capsule images in user space do get a random base, as described under the address layout above. `random_offset` draws from the CPU instruction or else the seeded RNG; when neither answers, the loader refuses the image with `no entropy for ASLR` rather than place it at a guessed base ([`src/elf/aslr/manager/entropy.rs:25-37`](../../src/elf/aslr/manager/entropy.rs#L25-L37 "random_offset"), [`src/elf/loader/core/loader/base_addr.rs:26`](../../src/elf/loader/core/loader/base_addr.rs#L26 "no entropy for ASLR")). A capsule stack and its `MkMmap` ranges are not randomised: they start at the fixed addresses given above.

What does run is the per-boot nonce. `init_boot_entropy` is the first stage of kernel init and calls `seed_boot_nonce` ([`src/kernel_core/init/entry/init_boot_entropy.rs:33-48`](../../src/kernel_core/init/entry/init_boot_entropy.rs#L33-L48 "seed_boot_nonce")). `collect_entropy` mixes cycle-counter jitter with RDRAND and RDSEED where the CPU has them ([`src/memory/kaslr/manager/entropy.rs:35-65`](../../src/memory/kaslr/manager/entropy.rs#L35-L65 "collect_entropy")). The serial line says `[BOOT-ENTROPY] nonce drawn, hardware generator present` or `absent`. Little reads the nonce in this release. The `derive_seed` of the physical allocator turns it into `random_seed` ([`src/memory/phys/allocator/random.rs:19-25`](../../src/memory/phys/allocator/random.rs#L19-L25 "derive_seed")), a field no allocation path reads. `create_proof` mixes it into the `memory::proof` audit records that the interrupt controller setup writes ([`src/memory/proof/manager/proof.rs:25-28`](../../src/memory/proof/manager/proof.rs#L25-L28 "create_proof")). The stack-canary code in `memory::hardening` also reads it in `generate_stack_canary`, but nothing on the boot path calls that code ([`src/memory/hardening/manager/init.rs:72-81`](../../src/memory/hardening/manager/init.rs#L72-L81 "generate_stack_canary")). The compiler adds no stack canaries either: neither `x86_64-nonos.json` nor `.cargo/config.toml` asks for a stack protector.

## Kernel heap

The global allocator is `KERNEL_HEAP`, a `SecureHeapAllocator` around a linked-list heap ([`src/memory/heap/manager/globals.rs:25-26`](../../src/memory/heap/manager/globals.rs#L25-L26 "SecureHeapAllocator")). It is set up early by `init_bootstrap` over a static `BOOTSTRAP_HEAP_SIZE` of 64 MiB in the kernel `.bss` ([`src/memory/heap/constants.rs:30`](../../src/memory/heap/constants.rs#L30 "BOOTSTRAP_HEAP_SIZE"), [`src/boot/main/core_init/cpu_tables.rs:43`](../../src/boot/main/core_init/cpu_tables.rs#L43 "init_bootstrap")).

Once paging is up, `init` adds a second region beside the bootstrap heap: physically contiguous RAM reached through the directmap, an eighth of the RAM of the machine, at least `SECOND_REGION_MIN` (32 MiB) and at most `SECOND_REGION_MAX` (256 MiB), halved until a run that size is free ([`src/memory/heap/manager/init.rs:37-69`](../../src/memory/heap/manager/init.rs#L37-L69 "SECOND_REGION_MIN"), [`src/memory/heap/constants.rs:39-40`](../../src/memory/heap/constants.rs#L39-L40 "SECOND_REGION_MAX"), [`src/memory/heap/manager/sizing.rs:22-25`](../../src/memory/heap/manager/sizing.rs#L22-L25 "second_region_size")). The serial line says `[HEAP] second region n MiB`, or `[HEAP] no second region: the bootstrap heap alone` ([`src/kernel_core/init/entry/init_heap_region.rs:25-30`](../../src/kernel_core/init/entry/init_heap_region.rs#L25-L30 "second region")). Neither region uses the `KHEAP_BASE` window, so the shutdown wipe erases the ranges `extents` reports, not the layout window ([`src/memory/heap/types/region_extent.rs:39-42`](../../src/memory/heap/types/region_extent.rs#L39-L42 "extents"), [`src/security/hardening/memory_sanitization/shutdown_wipe.rs:95`](../../src/security/hardening/memory_sanitization/shutdown_wipe.rs#L95 "extents")). A page mapped for a process is refused while the free space of the heap is under `USER_MAP_FLOOR`, so process mappings cannot use up the heap the kernel needs ([`src/memory/paging/manager/mapping/map.rs:88-93`](../../src/memory/paging/manager/mapping/map.rs#L88-L93 "USER_MAP_FLOOR")).

Every allocation carries a header with the magic `ALLOCATION_MAGIC`, `0xDEADBEEF`, and an 8-byte trailing canary `CANARY_VALUE`, `0xDEADBEEFCAFEBABE` ([`src/memory/heap/constants.rs:19-20`](../../src/memory/heap/constants.rs#L19-L20 "CANARY_VALUE")). Every block is zeroed on allocation and again on free, with no switch to turn either off ([`src/memory/heap/types/alloc_impl.rs:86`](../../src/memory/heap/types/alloc_impl.rs#L86 "write_bytes"), [`src/memory/heap/types/dealloc_impl.rs:81`](../../src/memory/heap/types/dealloc_impl.rs#L81 "write_bytes")). On free, a bad header or a changed `canary_value` prints a `[HEAP-GUARD]` line and the block is not returned to the heap ([`src/memory/heap/types/dealloc_impl.rs:53-73`](../../src/memory/heap/types/dealloc_impl.rs#L53-L73 "canary_value")). An allocation the heap cannot satisfy ends in `handle_oom`, which halts the CPU that asked; see [panic and boot stop](panic-and-boot-stop.md).

## Copying to and from user memory

`copy_from_user` and `copy_to_user` never dereference the user address. They run inside `run_without_interrupts`, validate the range, and move the bytes through the directmap ([`src/usercopy/copy.rs:28-39`](../../src/usercopy/copy.rs#L28-L39 "run_without_interrupts")).

- `check_range` refuses a null address, a length over `MAX_COPY_SIZE` (64 MiB), an overflowing range and anything past `0x7FFF_FFFF_FFFF` ([`src/usercopy/policy.rs:27-50`](../../src/usercopy/policy.rs#L27-L50 "MAX_COPY_SIZE")).
- Every page is walked in the live tables. `translate_read` needs a present user page, and `translate_write` also needs it writable ([`src/usercopy/walk/access.rs:37-46`](../../src/usercopy/walk/access.rs#L37-L46 "translate_write")).
- `copy_from_user_directmap` copies from the physical frame through the directmap, page by page, 4 KiB, 2 MiB or 1 GiB leaves alike ([`src/usercopy/direct.rs:25-44`](../../src/usercopy/direct.rs#L25-L44 "copy_from_user_directmap")).
- A long copy answers [TLB shootdowns](../overview/glossary-stark-proof.md#tlb-shootdown) every `SERVE_UNIT`, 64 KiB ([`src/smp/serve.rs:48`](../../src/smp/serve.rs#L48 "SERVE_UNIT")).

This is also why SMAP is safe to turn on: the kernel reaches user memory only through the directmap, which has no user bit, so a supervisor access to a user page never happens, as the note before the `init_mmu` call records ([`src/kernel_core/init/entry/init_vm_and_protection.rs:40-48`](../../src/kernel_core/init/entry/init_vm_and_protection.rs#L40-L48 "init_mmu")). The range check, the `policy` module, is compiled into the `kernel_proofs` [proof crate](../overview/glossary-peer-list.md#proof-crate) ([`userland/kernel_proofs/src/usercopy/mod.rs:22-27`](../../userland/kernel_proofs/src/usercopy/mod.rs#L22-L27 "policy")), which passed its 3535 tests on 2026-12-21.

## Limits

- The kernel image sits at the same address on every boot. Only capsule images get a random base.
- The kernel heap is the 64 MiB bootstrap heap plus a second region of 32 MiB to 256 MiB. An allocation it cannot satisfy halts the CPU that asked.
- Kernel functions carry no stack canaries.
- Until `clear_low_half` runs, the loader identity window is writable and executable.

## See also

- [Frame allocator](frame-allocator.md)
- [Kernel MMIO mappings and memory usage counters](memory-mmio-and-stats.md)
- [Page info records and frame reference counts](memory-page-info.md)
- [Boot handoff](boot-handoff.md)
- [Scheduler and SMP](scheduler-and-smp.md)
- [Hardware broker](hardware-broker.md)
- [IOMMU](iommu.md)
- [Capsule isolation](../security/capsule-isolation.md)
- [Protections and limits](../security/protections-and-limits.md)
