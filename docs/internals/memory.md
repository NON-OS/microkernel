# memory

`src/memory/` is the kernel memory authority: physical frame allocation, virtual-memory paging and page tables, per-process address spaces, the global kernel heap, the IOMMU domain types, and the memory-hardening layers (KASLR, encryption, access proofs). The kernel allocates no DMA buffers itself: device memory is granted to driver capsules through the broker and `MkDmaMap`. Most of the kernel reaches it through one facade, `crate::memory::unified`, rather than the allocators underneath.

At 628 files it is the second-largest module, because each allocator, each paging operation and each protection is its own small, separately testable file. The map below groups them by job.

## The layers

```mermaid
flowchart TB
    unified["unified facade<br/>map_memory / unmap_memory / virt_to_phys"]
    unified --> paging["paging / mmu<br/>page tables, address spaces, TLB"]
    unified --> heap["heap<br/>#[global_allocator] SecureHeapAllocator"]
    unified --> phys["frame allocation<br/>phys / frame_alloc / buddy_alloc"]
    paging --> phys
    heap --> phys
    unified --> iommu["iommu<br/>IommuDomain, DeviceAddress"]
    paging --> arch["arch::paging<br/>CR3, TLB invalidation (x86_64)"]
    subgraph sec["hardening"]
        kaslr["kaslr"]
        enc["encryption (SME/SEV/TME)"]
        proof["access proof"]
    end
    unified --> sec
```

Read it top-down: callers use the unified facade; it maps through the paging layer, which draws frames from the physical allocators and programs the real page tables through `arch::paging`. The heap is a global allocator backed by the same frame layer. `IommuDomain` sits beside paging and holds the device-side translations. The hardening layers wrap all of it.

## The subtree

```
src/memory/
  mod.rs, api.rs, stats.rs       the re-export hub and process-memory helpers
  unified/                       THE public facade: mapping, translate, system, tlb
  addr/                          PhysAddr, VirtAddr and the x86_64 address math
  phys/                          physical frame allocator (bitmap, zones, contiguous)
  frame_alloc/                   the global frame manager over phys
  buddy_alloc/                   the buddy allocator
  page_info/, asid_store/        per-frame reference counts; stores into another address space
  paging/                        page tables + address spaces
    manager/api/mapping/         one file per map/unmap operation (user, kernel, huge, mmio, dma)
    manager/address_space/       create / switch / cleanup an address space
    protection/, translation/, shootdown/, faults/, tlb/
  mmu/                           (x86_64) the MMU driver behind paging
  layout/, kaslr/                VM layout constants and KASLR
  heap/                          the global kernel heap (SecureHeapAllocator)
  iommu/                         IommuDomain, DeviceAddress, DomainId, the VT-d-facing types
  mmio/                          MMIO mapping and ordering backends
  hardening/, encryption/, proof/, safety/
```

## Key items

| Item | Where | What it does |
|---|---|---|
| `map_memory` | [`src/memory/unified/mapping.rs:28`](../../src/memory/unified/mapping.rs#L28 "map_memory") | The unified entry to map a virtual range. |
| `unmap_memory` | [`src/memory/unified/mapping.rs:68`](../../src/memory/unified/mapping.rs#L68 "unmap_memory") | The unified unmap. |
| `virt_to_phys` | [`src/memory/unified/translate.rs:29`](../../src/memory/unified/translate.rs#L29 "virt_to_phys") | Translate a virtual address to physical. |
| `init_all_memory_subsystems` | [`src/memory/unified/system.rs:23`](../../src/memory/unified/system.rs#L23 "init_all_memory_subsystems") | Bring-up of every memory subsystem; the boot path does not call it. |
| `struct SecureHeapAllocator` | [`src/memory/unified/system.rs:23`](../../src/memory/unified/system.rs#L23 "init_all_memory_subsystems") | The kernel heap allocator. |
| `#[global_allocator]` | `src/memory/heap/manager/globals.rs:24` | The live global heap static. |
| `allocate_frame` (global) | [`src/memory/frame_alloc/manager/alloc.rs:26`](../../src/memory/frame_alloc/manager/alloc.rs#L26 "allocate_frame") | Allocate one physical frame. |
| `allocate_frame` (phys) | [`src/memory/phys/allocator/alloc.rs:20`](../../src/memory/phys/allocator/alloc.rs#L20 "allocate_frame") | The physical-layer frame allocation with flags. |
| `map_page` | [`src/memory/paging/manager/api/mapping/map_page.rs:27`](../../src/memory/paging/manager/api/mapping/map_page.rs#L27 "map_page") | The core page-table map. |
| `create_address_space` | [`src/memory/paging/manager/address_space/create.rs:48`](../../src/memory/paging/manager/address_space/create.rs#L48 "create_address_space") | Create a per-process address space. |
| `switch_address_space` | `src/memory/paging/manager/address_space/switch.rs:21` | Switch the active address space. |
| `struct IommuDomain` | [`src/memory/iommu/domain.rs:31`](../../src/memory/iommu/domain.rs#L31 "IommuDomain") | A device DMA domain (`allocate` at `:33`, `map` at `:57`). |
| `struct PhysAddr` / `struct VirtAddr` | [`src/memory/addr/phys.rs:19`](../../src/memory/addr/phys.rs#L19 "PhysAddr") / `virt.rs:19` | The two address newtypes. |

## Wiring

- **Calls into:** [arch](arch.md) above all: `arch::paging` reads and writes CR3, invalidates the TLB, and describes PTEs; memory also uses `arch::run_without_interrupts` and the time counter. It calls [process](process.md) for the current pid and process table (in `api.rs`), and `copy_from_user` in [usercopy](syscall.md#usercopy) for the process-memory read helper.
- **Called by:** nearly everything: the heaviest consumers are [arch](arch.md) and [elf](elf.md), then [process](process.md), [hardware](hardware.md), [drivers](hardware.md#drivers), [syscall](syscall.md), [smp](process.md#smp), [fs](fs.md) and [boot](boot.md).
- **Arch gating:** `encryption/` and `mmu/` are x86_64-only; `iommu/` builds everywhere but refuses mappings where there is no backend (no SMMU on ARM yet). `mod.rs` keeps some `nonos_*` legacy aliases because storage and SMP paths still resolve through them.

## See also

- [Memory and paging](../kernel/memory-and-paging.md) and [Frame allocator](../kernel/frame-allocator.md): the behavior side.
- [IOMMU](../kernel/iommu.md): how the `IommuDomain` types here are driven from the broker.
- [arch](arch.md): the x86_64 paging and TLB primitives memory sits on.
- [hardware](hardware.md): the broker that asks memory for DMA grants and domains.
