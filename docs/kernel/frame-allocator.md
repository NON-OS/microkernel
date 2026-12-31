# Frame allocator

How the NONOS kernel learns which physical memory it may use, hands out 4 KiB frames, and turns frames into kernel virtual ranges such as process kernel stacks.

## The pieces

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart TD
    MM[memory map] --> P[phys bitmap]
    P --> D[DMA pools]
    P --> F[frame_alloc]
    F --> PM[paging manager]
    F --> V[VmapAllocator]
    V --> PA[allocate_guarded]
    PA --> KS[kernel stacks]
```

- The UEFI memory map from the [boot handoff](../overview/glossary-amnesic-boot.md#boot-handoff) says which RAM is usable.
- `phys` is a bitmap with one bit per 4 KiB frame. It alone hands out physical memory.
- `frame_alloc` is the entry point the rest of the kernel calls. It draws from `phys` and from nothing else. The paging manager takes every new page-table frame from its `allocate_frame` ([`src/memory/paging/table_frames.rs:32`](../../src/memory/paging/table_frames.rs#L32 "allocate_frame")).
- `VmapAllocator` is a buddy allocator over a kernel virtual window. `buddy_alloc::allocate_guarded` takes a range of it, leaves the lowest page unmapped as a guard, and backs every other page with a frame ([`src/memory/buddy_alloc/allocator/api/guarded.rs:40-67`](../../src/memory/buddy_alloc/allocator/api/guarded.rs#L40-L67 "allocate_guarded")).
- Two [DMA pools](../overview/glossary-dma-pool.md#dma-pool) are carved out of the bitmap at boot: a low one below 4 GiB for devices that can only address 32 bits, and a high one for display surfaces.

## From the memory map to the bitmap

`init_memory` runs in the first stages of kernel init ([`src/kernel_core/init/memory/setup.rs:29-77`](../../src/kernel_core/init/memory/setup.rs#L29-L77 "init_memory")). It takes the span from the lowest usable frame at or above 1 MiB to the highest usable frame. If the map gives no usable span of at least 1 MiB it uses 1 MiB to 2 GiB instead, and the end is capped at `MAX_PHYSICAL_MEMORY`, the end of the direct map: 256 GiB on x86_64, all of what the loader maps ([`src/memory/phys/constants/bitmap.rs`](../../src/memory/phys/constants/bitmap.rs "MAX_PHYSICAL_MEMORY")). The span is no longer than `MAX_MANAGED_SPAN`, 512 GiB, whose bitmap is a quarter of the bootstrap heap it comes from; a longer run of RAM is cut at that length from its start. Usable RAM left outside the span is said on serial at boot (`[MEM] ... MiB of usable RAM lies past the managed span, unused`).

`phys_init` allocates the bitmap for that span from the kernel heap ([`src/memory/phys/allocator/api.rs:67-74`](../../src/memory/phys/allocator/api.rs#L67-L74 "phys_deallocate_frame")). Only map entries of type `CONVENTIONAL` count as usable, through `usable_regions` ([`src/boot/handoff/types/memory_read.rs:46-53`](../../src/boot/handoff/types/memory_read.rs#L46-L53 "usable_regions")). `phys_keep_usable` then marks every frame of the span that no usable region covers as taken: holes, device windows, firmware and the data of the loader itself ([`src/memory/phys/allocator/reserve.rs:52-61`](../../src/memory/phys/allocator/reserve.rs#L52-L61 "phys_keep_usable")). The walk over the sorted regions is `walk_usable` ([`src/memory/phys/usable_span.rs:31-54`](../../src/memory/phys/usable_span.rs#L31-L54 "walk_usable")). The same file is compiled into the `kernel_proofs` [proof crate](../overview/glossary-peer-list.md#proof-crate) as its `usable_span` module, which is tested on the host ([`userland/kernel_proofs/src/memory/phys/mod.rs:63-64`](../../userland/kernel_proofs/src/memory/phys/mod.rs#L63-L64 "usable_span")) and passed, with the rest of its 3535 tests, on 2026-12-21.

The result is one line on the [serial console](../overview/glossary-rollback-index.md#serial-console) from `say_managed` ([`src/kernel_core/init/memory/span.rs:37-42`](../../src/kernel_core/init/memory/span.rs#L37-L42 "say_managed")):

```text
[MEM] 3967 MiB free to allocate, in a span of 0x100000..0x180000000
```

The numbers depend on the machine; the example is the one in the comment of the code itself. If the bitmap over the whole span cannot be set up, `bring_up` manages the largest single usable region instead and prints `[MEM] the whole span refused; managing the largest region`. The boot stops when the map names no usable memory above 1 MiB, when neither span can be managed, or when the live page tables cannot be read whole ([`src/kernel_core/init/memory/bring_up.rs:45-60`](../../src/kernel_core/init/memory/bring_up.rs#L45-L60 "bring_up")). There is no fixed span to fall back on ([`src/kernel_core/init/memory/fallback.rs:17-20`](../../src/kernel_core/init/memory/fallback.rs#L17-L20 "guessed span")).

Last, `find_low_dma_region` picks usable memory between `DMA_POOL_MIN_BASE`, 16 MiB, and `DMA_CEILING_32BIT`, 4 GiB, for the 32-bit DMA pool, and those frames are reserved so the bitmap never hands them out ([`src/kernel_core/init/memory/low_dma.rs:24-28`](../../src/kernel_core/init/memory/low_dma.rs#L24-L28 "DMA_CEILING_32BIT"), [`src/kernel_core/init/memory/setup.rs:70-75`](../../src/kernel_core/init/memory/setup.rs#L70-L75 "init_display_pool")). The display pool is one high contiguous run that `init_display_pool` takes from the bitmap with `HIGH` ([`src/hardware/broker/dma/pool/display.rs:37-55`](../../src/hardware/broker/dma/pool/display.rs#L37-L55 "init_display_pool")). Both pools belong to the [hardware broker](hardware-broker.md).

## Allocating and freeing frames

`allocate_frame` in `phys` is a next-fit scan: it starts at a hint just past the last frame it gave out and wraps around the bitmap ([`src/memory/phys/allocator/alloc.rs:20-53`](../../src/memory/phys/allocator/alloc.rs#L20-L53 "allocate_frame")). With the `HIGH` flag it scans down from the top instead. With `ZERO` it clears the frame through the [directmap](../overview/glossary-claim-epoch.md#directmap) before returning it.

`deallocate_frame` refuses a frame below or above the span, a misaligned address, and a frame that is already free, which it reports as `DoubleFree` ([`src/memory/phys/allocator/alloc.rs:72-85`](../../src/memory/phys/allocator/alloc.rs#L72-L85 "DoubleFree")).

`allocate_contiguous` finds a run of free frames, from the bottom or with `HIGH` from the top. With `DMA32` it refuses a run that would end above 4 GiB, before claiming anything ([`src/memory/phys/allocator/contiguous.rs:15-57`](../../src/memory/phys/allocator/contiguous.rs#L15-L57 "DMA32")). The flags are defined in `AllocFlags` ([`src/memory/phys/types/flags.rs:22-31`](../../src/memory/phys/types/flags.rs#L22-L31 "AllocFlags")).

Kernel code outside the memory subsystem goes through `frame_alloc`. Its `alloc` draws only from `phys`, and an exhausted bitmap returns nothing ([`src/memory/frame_alloc/types/ops.rs:27-45`](../../src/memory/frame_alloc/types/ops.rs#L27-L45 "alloc")). There is no fallback pool: the comment in `alloc` records why a second range over 16 MiB to 512 MiB was taken out. `deallocate_frame` zeroes the frame before it frees it ([`src/memory/frame_alloc/manager/alloc.rs:56-60`](../../src/memory/frame_alloc/manager/alloc.rs#L56-L60 "deallocate_frame")). Page-table builders from the `x86_64` crate draw frames through `X86FrameAllocator`, implemented on the same allocator ([`src/memory/frame_alloc/types/x86_shim.rs:29-33`](../../src/memory/frame_alloc/types/x86_shim.rs#L29-L33 "X86FrameAllocator")).

## The free count, the claim that keeps a reserve and the reported free

The count of free frames is a field of the allocator state, moved by the bitmap view on every change of a bit: `set` takes one off when the bit was clear, `clear` adds one when it was set, and `zero` sets it to the length of the map ([`src/memory/phys/bitmap/view.rs:68-91`](../../src/memory/phys/bitmap/view.rs#L68-L91 "saturating_sub"), [`src/memory/phys/bitmap/view.rs:112-119`](../../src/memory/phys/bitmap/view.rs#L112-L119 "self.len")). `get_zone_stats`, and so `total_free_frames`, reads that field under the lock instead of counting every bit ([`src/memory/phys/allocator/query.rs:22-27`](../../src/memory/phys/allocator/query.rs#L22-L27 "free_frames")).

The search for a run from the top reads the map one 64-bit word at a time ([`src/memory/phys/bitmap/word_scan.rs:68-100`](../../src/memory/phys/bitmap/word_scan.rs#L68-L100 "scan_high")). `allocate_contiguous` with `HIGH` reads it in one stretch over the whole map, as before. `phys_alloc_contiguous_keeping(pages, HIGH, keep)` reads it in stretches of `SCAN_WORDS`, 4 096 words or 262 144 frames, one hold of the lock each. After every hold of the search that does not end it, the lock is let go and shootdowns are served, and after every eighth such hold the searcher yields ([`src/memory/phys/allocator/stretched.rs:38-53`](../../src/memory/phys/allocator/stretched.rs#L38-L53 "YIELD_EVERY"), [`src/memory/phys/allocator/keeping.rs:53-92`](../../src/memory/phys/allocator/keeping.rs#L53-L92 "between")). A run is at most `RUN_MAX`, 65 536 frames ([`src/memory/phys/allocator/keeping.rs:41`](../../src/memory/phys/allocator/keeping.rs#L41 "RUN_MAX")). The run found is checked again in the hold that claims it: still free, met by no hold of the quarantine, and `promised + pages + FRAME_RESERVE + keep` at most the free count, where `promised` is every frame promised to a load and not yet taken, a sum that refuses on overflow ([`src/memory/phys/allocator/promise_rule.rs:29-32`](../../src/memory/phys/allocator/promise_rule.rs#L29-L32 "admits"), [`src/memory/phys/allocator/keeping_claim.rs:39-58`](../../src/memory/phys/allocator/keeping_claim.rs#L39-L58 "held_top")). A frame of it taken or held meanwhile moves the search on below the highest such frame, so a run under that frame that overlaps the old candidate is still found; at most `RETRIES`, 4, times, then, as for a broken reserve or no run, the answer is `OutOfMemory`. Flags other than `HIGH` are refused with `UnsupportedFlags`, no pages with `ZeroFrameCount`, a run past `RUN_MAX` with `RunTooLong`. No errno is given here; nothing calls it yet. An image load sets its frames aside before it takes the first: a promise of `pages` with `keep` adds them to `promised` by the same rule, every page frame of the loader comes off the promise, and the frames the load leaves are given back ([`src/memory/phys/allocator/promised.rs:38`](../../src/memory/phys/allocator/promised.rs#L38 "make"), [`src/memory/frame_alloc/manager/promise.rs:28`](../../src/memory/frame_alloc/manager/promise.rs#L28 "FramePromise")).

The spin lock is not fair, so a page fault spinning on another CPU waits at most eight holds of one searcher: each a stretch that reads at most `SCAN_WORDS` words, or a claim that reads at most `RUN_MAX / 64` words and sets at most `RUN_MAX` bits, one bit at a time ([`src/memory/phys/bitmap/range.rs:28-32`](../../src/memory/phys/bitmap/range.rs#L28-L32 "set_bit_range")). That bound is in work, not time: no benchmark measures it yet.

`phys_free_contiguous_reported` answers `Freed`, `Kept` by the quarantine, or `Refused` with the error `free_contiguous` gives for the same run, or `RunTooLong` past `RUN_MAX` ([`src/memory/phys/allocator/free_run.rs:27-37`](../../src/memory/phys/allocator/free_run.rs#L27-L37 "FreeReport")). It checks the whole run first, then zeroes it `ZERO_UNIT`, 16 frames, per hold, and frees it in a last hold. Each of those holds asks the quarantine first: a run a device may still reach is kept whole and nothing more of it is written, and its free is recorded with `zero` ([`src/memory/phys/allocator/reported.rs:39-97`](../../src/memory/phys/allocator/reported.rs#L39-L97 "ZERO_UNIT")). So no frame is freed before the whole run is zeroed. When the hold ends, `release_lent` frees such a run through the reported free, which zeroes it whole first ([`src/memory/phys/quarantine.rs:79-104`](../../src/memory/phys/quarantine.rs#L79-L104 "reported")); a run `free_contiguous` leaves to the quarantine is freed as before, unzeroed. The reported free lets the lock go between its holds but does not yield. The `kernel_proofs` crate runs these files on the host over the real bitmap view and a host quarantine built from the real rule files ([`userland/kernel_proofs/src/memory/phys/mod.rs`](../../userland/kernel_proofs/src/memory/phys/mod.rs)); those tests are predictions, not a booted run.

## Kernel virtual ranges

`VmapAllocator` is a buddy allocator over the 256 MiB vmap window, with block orders from `MIN_ORDER`, 12, to `MAX_ORDER`, 20, that is 4 KiB to 1 MiB ([`src/memory/buddy_alloc/allocator/core.rs:18-56`](../../src/memory/buddy_alloc/allocator/core.rs#L18-L56 "MAX_ORDER"), [`src/memory/buddy_alloc/constants/orders.rs:17-19`](../../src/memory/buddy_alloc/constants/orders.rs#L17-L19 "MAX_ORDER")). A request larger than 1 MiB fails with `AllocationTooLarge` ([`src/memory/buddy_alloc/allocator/alloc.rs:40-44`](../../src/memory/buddy_alloc/allocator/alloc.rs#L40-L44 "AllocationTooLarge")).

`allocate_guarded` takes a range from it with an unmapped guard page below, backs each page with a frame from `frame_alloc` and maps it (`src/memory/buddy_alloc/allocator/api/guarded.rs`). `release` gives pages back in a fixed order: unmap up to 32 pages under one [TLB shootdown](../overview/glossary-stark-proof.md#tlb-shootdown), free the frames, then free the range ([`src/memory/buddy_alloc/allocator/api/release.rs:43-66`](../../src/memory/buddy_alloc/allocator/api/release.rs#L43-L66 "release")). Freeing a frame while another CPU might still translate to it would let that CPU reach memory that now belongs to someone else.

Its main user is `allocate_kernel_stack`, which gives every process a kernel-only stack of `KERNEL_STACK_SIZE`, 64 KiB, from `allocate_guarded`, and refuses the stack if the guard page below it turns out to be mapped (`src/kernel_core/process_spawn/kernel_stack.rs`, [`src/process/userspace/constants.rs:35-36`](../../src/process/userspace/constants.rs#L35-L36 "KERNEL_STACK_SIZE")).

## Modules that are present but not on the boot path

One piece exists in the tree and is not used to boot in this release:

- `init_all_memory_subsystems` would start every memory module from a fixed 1 MiB to 1 GiB span, but the boot path does not call it ([`src/memory/unified/system.rs:23-34`](../../src/memory/unified/system.rs#L23-L34 "init_all_memory_subsystems")).

## Limits

- Physical memory past the direct map, above 256 GiB on x86_64, is not managed: the kernel cannot reach it, and the boot line counts it ([`src/kernel_core/init/memory/fallback.rs`](../../src/kernel_core/init/memory/fallback.rs "left_out")).
- The bitmap has one lock, `ALLOCATOR` ([`src/memory/phys/allocator/api.rs:26`](../../src/memory/phys/allocator/api.rs#L26 "ALLOCATOR")), and `frame_alloc` has its own, `GLOBAL_ALLOCATOR` ([`src/memory/frame_alloc/manager/global.rs:24`](../../src/memory/frame_alloc/manager/global.rs#L24 "GLOBAL_ALLOCATOR")). A frame taken through `frame_alloc` takes both.
- The scan for one frame is linear, a bit at a time. On a nearly full machine one allocation can walk the whole bitmap. The search for a run from the top reads a word at a time.
- Every range `allocate_guarded` hands out comes from the one 512 MiB vmap window ([`src/memory/layout/constants/mmio.rs:19-20`](../../src/memory/layout/constants/mmio.rs#L19-L20 "VMAP_SIZE")). A 64 KiB kernel stack and its 4 KiB guard round up to a 128 KiB block ([`src/memory/buddy_alloc/constants/helpers.rs:26-33`](../../src/memory/buddy_alloc/constants/helpers.rs#L26-L33 "size_to_order")), so the 4096 tasks the machine may have alive (`MAX_TASKS`) fit exactly, which `kernel_stack.rs` asserts at build time.
- Allocation order is not randomised. `init` stores a `random_seed` drawn from the boot nonce, but nothing reads it ([`src/memory/phys/allocator/init.rs:69`](../../src/memory/phys/allocator/init.rs#L69 "random_seed")). The scan for one frame starts at the frame after the one it last gave, and a `HIGH` scan from the top of the map ([`src/memory/phys/allocator/alloc.rs:21-34`](../../src/memory/phys/allocator/alloc.rs#L21-L34 "next_hint")), so the order follows the order of the calls.

## See also

- [Memory and paging](memory-and-paging.md)
- [Boot handoff](boot-handoff.md)
- [Hardware broker](hardware-broker.md)
- [Processes and spawn](processes-and-spawn.md)
- [Scheduler and SMP](scheduler-and-smp.md)
