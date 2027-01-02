# memory

`src/memory/` is the memory authority of the kernel: physical frames, page tables and per-process address spaces, the global kernel heap, the IOMMU domain types, and the hardening layers (KASLR, SME/SEV and TME encryption on x86_64, access proofs) ([`src/memory/mod.rs:17`](../../src/memory/mod.rs#L17 "Canonical")). It guarantees that every page-table change to a present entry is flushed on every CPU that may cache it before the change is relied on, and that no CPU waits for those acknowledgements while it holds the paging lock ([`src/memory/paging/manager/shootdown/mod.rs:17`](../../src/memory/paging/manager/shootdown/mod.rs#L17 "shootdown")).

The directory holds 555 Rust files (2026-12-14), most of them one operation each.

## The layers

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    callers["kernel callers"] -->|map, unmap, translate| unified["unified facade"]
    callers -->|alloc| heap["KERNEL_HEAP"]
    unified -->|PAGING_MANAGER| paging["paging manager"]
    paging -->|PML4 and table frames| frames["frame_alloc and phys"]
    heap -->|regions| frames
    paging -->|CR3, invlpg| arch["arch::paging"]
    paging -->|flush owed| shoot["shootdown IPI or NMI"]
    shoot -->|ack past 2000 ms| halt["panic NMI, halt"]
    classDef ring0 fill:#e8eef8,stroke:#4a6fa5,color:#1f2328
    classDef ring3 fill:#eef5ea,stroke:#4f7f3a,color:#1f2328
    classDef trusted fill:#f1ecf8,stroke:#6a4fa5,color:#1f2328
    classDef refused fill:#f8ecec,stroke:#a54f4f,color:#1f2328,stroke-dasharray:4 3
    class callers,unified,heap,paging,frames,arch,shoot ring0
    class halt refused
```

## Paging and its lock

`PAGING_MANAGER` is one `PagingManager` behind a `TicketMutex`, so CPUs mapping page by page take turns instead of one winning every time ([`src/memory/paging/manager/api/globals.rs:26`](../../src/memory/paging/manager/api/globals.rs#L26 "PAGING_MANAGER")). It is taken with `lock_responsive` and interrupts masked: a CPU spinning for it answers TLB shootdowns itself, since an interrupt-masked spin that cannot acknowledge a shootdown deadlocks the machine ([`src/smp/responsive.rs:53`](../../src/smp/responsive.rs#L53 "lock_responsive")).

The page fault path shows the order. The thread group a demand fill is charged to is read from the process table before the paging lock; the fault is resolved under the lock; the remote flush a copy-on-write owes is committed after it is released ([`src/memory/paging/manager/api/faults.rs:28-49`](../../src/memory/paging/manager/api/faults.rs#L28-L49 "handle_page_fault")):

```rust
    let flush = without_interrupts(|| {
        let mut manager = lock_responsive(&PAGING_MANAGER);
        manager.handle_page_fault(virtual_addr, error_code, group, &PAGING_STATS)
    })?;
    /*
     * After the lock: a copy-on-write resolution replaces a present entry and
     * owes a remote flush; a demand fill owes none.
     */
    flush.commit();
```

A demand fill is charged to a per-group budget under its own leaf lock; past the budget the fault is refused and the thread ends ([`src/memory/paging/manager/faults/demand_cap.rs:25`](../../src/memory/paging/manager/faults/demand_cap.rs#L25 "BUDGET")).

## Address spaces

`create_address_space` takes a fresh PML4 frame and clones the kernel half into it; the user half starts empty. The kernel-half PDPTs are seeded once, so every address space shares them and a later kernel-half mapping reaches all of them. A failed clone removes the space and frees the frame, and the ASID directory names a space only once it is whole ([`src/memory/paging/manager/address_space/create.rs:47`](../../src/memory/paging/manager/address_space/create.rs#L47 "create_address_space")).

## TLB shootdown

Every mutation of a present entry flushes locally first, then IPIs the CPUs running the same ASID, or every online CPU for a kernel-half flush (`ASID_KERNEL` 0). Installing over an absent entry sends nothing ([`src/memory/paging/manager/pending_flush_install.rs:59`](../../src/memory/paging/manager/pending_flush_install.rs#L59 "after_install")). On aarch64 a CPU can still fault on such a page, from a walk made before the entry was written, so a kernel load or store, or a user load, store or fetch, runs again when the walker finds its page by then, 8 times within 10 ms at most ([`src/arch/aarch64/exceptions/early_walk/mod.rs:49`](../../src/arch/aarch64/exceptions/early_walk/mod.rs#L49 "is_over")). On aarch64 one invalidation reaches every CPU, so an entry is cleared and invalidated everywhere under the paging lock, before another CPU can find it absent ([`src/memory/paging/manager/pending_flush.rs:64`](../../src/memory/paging/manager/pending_flush.rs#L64 "after_remove")); the round is still made, since a copy to or from user memory that translated the page in software ends only at its acknowledgement. A target there invalidates nothing of its own before it acknowledges ([`src/memory/paging/manager/shootdown/handle.rs:69`](../../src/memory/paging/manager/shootdown/handle.rs#L69 "reaches_every_cpu")). An ack later than `SHOOTDOWN_WARN_MS` (50 ms) is reported and the round re-sent as an NMI; past `SHOOTDOWN_TIMEOUT_MS` (2,000 ms) the originator stops every other CPU with the panic NMI and halts, because a stale entry could back freed DMA or MMIO ([`src/memory/paging/manager/shootdown/request.rs:32`](../../src/memory/paging/manager/shootdown/request.rs#L32 "SHOOTDOWN_TIMEOUT_MS")). Rounds are serialized by `SHOOTDOWN_LOCK` ([`src/memory/paging/manager/shootdown/request.rs:45`](../../src/memory/paging/manager/shootdown/request.rs#L45 "SHOOTDOWN_LOCK")).

## Frames and heap

| Item | Where | What it does |
|---|---|---|
| `KERNEL_HEAP` | [`heap/manager/globals.rs:25`](../../src/memory/heap/manager/globals.rs#L25 "KERNEL_HEAP") | The `#[global_allocator]`, a `SecureHeapAllocator`; zero on alloc and on free default on. |
| `SecureHeapAllocator` | [`heap/types/allocator.rs:33`](../../src/memory/heap/types/allocator.rs#L33 "SecureHeapAllocator") | A `LockedHeap` with a canary, recorded bounds and a second region. |
| `allocate_frame` | [`frame_alloc/manager/alloc.rs:26`](../../src/memory/frame_alloc/manager/alloc.rs#L26 "allocate_frame") | One frame from `GLOBAL_ALLOCATOR` ([`frame_alloc/manager/global.rs:24`](../../src/memory/frame_alloc/manager/global.rs#L24 "GLOBAL_ALLOCATOR")). |
| `allocate_frame` (phys) | [`phys/allocator/alloc.rs:20`](../../src/memory/phys/allocator/alloc.rs#L20 "allocate_frame") | The physical allocator under its `ALLOCATOR` lock ([`phys/allocator/api.rs:26`](../../src/memory/phys/allocator/api.rs#L26 "ALLOCATOR")). |
| `virt_to_phys` | [`unified/translate.rs:29`](../../src/memory/unified/translate.rs#L29 "virt_to_phys") | Translate a virtual address. |
| `map_page` | [`paging/manager/api/mapping/map_page.rs:27`](../../src/memory/paging/manager/api/mapping/map_page.rs#L27 "map_page") | The core page-table map. |
| `switch_address_space` | [`paging/manager/api/lookup.rs:50`](../../src/memory/paging/manager/api/lookup.rs#L50 "switch_address_space") | Load the root of an ASID. |
| `IommuDomain` | [`iommu/domain.rs:31`](../../src/memory/iommu/domain.rs#L31 "IommuDomain") | A device DMA domain. |
| `PhysAddr` | [`addr/phys.rs:19`](../../src/memory/addr/phys.rs#L19 "PhysAddr") | The physical address newtype; `VirtAddr` is beside it. |

Paths in the table are under `src/memory/`. `init_all_memory_subsystems` brings up layout, phys, frames, heap, buddy, safety and KASLR in order and returns the first error; the boot path does not call it ([`src/memory/unified/system.rs:23`](../../src/memory/unified/system.rs#L23 "init_all_memory_subsystems")).

## Limits

- `encryption/` and `mmu/` are x86_64 only ([`src/memory/mod.rs:39`](../../src/memory/mod.rs#L39 "encryption"), [`src/memory/mod.rs:51`](../../src/memory/mod.rs#L51 "mmu")). With no remapping unit in service a device reaches all of memory, so such a boot stops on the refusal card unless the person set DMA protection off in the boot menu, and then only an allowlist of one storage and one display controller goes unconfined ([`src/memory/iommu/no_iommu_rule.rs:19`](../../src/memory/iommu/no_iommu_rule.rs#L19 "VT-d")).
- `nonos_*` aliases remain for drivers, storage and SMP callers ([`src/memory/mod.rs:23`](../../src/memory/mod.rs#L23 "aliases")).

## Check it yourself

```sh
cargo test --manifest-path userland/shootdown_proofs/Cargo.toml
grep -n 'SHOOTDOWN_TIMEOUT_MS\|SHOOTDOWN_WARN_MS' src/memory/paging/manager/shootdown/request.rs
```

See also: [Memory and paging](../kernel/memory-and-paging.md), [Frame allocator](../kernel/frame-allocator.md), [IOMMU](../kernel/iommu.md), [arch](arch.md).
