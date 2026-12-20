# ADR 0009: MemoryObjects and address spaces as capability objects

**Status:** accepted, 2026-12-20. Design only: this record changes no code. It fixes the meaning of the seven memory calls of the target surface (`KMEM`, `KSEL`, `KASN`, `KMAP`, `KUNM`, `KPRT`, `KACP`) before the first of them lands.

How to read it. A sentence about the tree as it stands cites the file and line it rests on. A sentence under a heading marked proposed describes code that does not exist.

| Page | What it holds |
|---|---|
| this page | the context, what the code does today, the decision, the alternatives |
| [rules](0009-memory-objects-rules.md) | the rights, the mapping record, W^X, sealing, revocation, the page budget, each call and its refusals |
| [plan](0009-memory-objects-plan.md) | the implementation units in landing order, the proofs of each, the ring-3 user, the open questions |

## Context

The target object model names a MemoryObject, a list of frames mapped into several address spaces, with the rights `Map`, `MapWrite`, `Seal`, `Read` and `DmaMap`, and an AddressSpace with `Map`, `Unmap`, `Protect`, `Copy` and `Start` ([`docs/architecture/07-target-object-model.md:59`](../docs/architecture/07-target-object-model.md#L59 "AddressSpace"), [`:63`](../docs/architecture/07-target-object-model.md#L63 "MemoryObject")). The surface page gives the seven calls their arguments ([`docs/architecture/08-target-syscall-surface-calls.md:63-69`](../docs/architecture/08-target-syscall-surface-calls.md#L63-L69 "mem_create")). Neither page says how a mapping meets W^X, what revoking a MemoryObject does to the pages already mapped from it, or what a page costs its maker. This record answers those three, and the units after it follow from the answers.

## What the code does today

1. **The capability core knows the kinds but makes two.** Kinds are numbered address space 1 and memory object 5, and only endpoint and notification have constants ([`src/capabilities/core/types.rs:29-34`](../src/capabilities/core/types.rs#L29-L34 "KIND_ENDPOINT")). `make` refuses any kind its rights table lacks and places the root under class IPC ([`src/capabilities/core/make.rs:30`](../src/capabilities/core/make.rs#L30 "CLASS_IPC"), [`:55-58`](../src/capabilities/core/make.rs#L55-L58 "rights_of")).
2. **A slot is 40 bytes of authority.** `Cap` holds the object id, kind, class, 16 bits of rights, badge, parent and birth step ([`src/capabilities/core/types.rs:54-62`](../src/capabilities/core/types.rs#L54-L62 "Cap")). A slot holds no pointer into memory the object owns.
3. **Revoke clears slots and nothing else.** It walks the derivation subtree of a slot in post-order and clears each slot it finds ([`src/capabilities/core/revoke.rs:18-26`](../src/capabilities/core/revoke.rs#L18-L26 "Revoke")). An object no slot names is freed by a sweep ([`src/capabilities/core/objects.rs:20-22`](../src/capabilities/core/objects.rs#L20-L22 "sweep")).
4. **The quota counts objects, not pages.** A process may have 64 live objects it made, 1024 with RegisterService, taken from its class mask ([`src/capabilities/core/quota.rs:25-42`](../src/capabilities/core/quota.rs#L25-L42 "limit_for")).
5. **Shared memory is the surface registry.** A share names receivers by pid ([`src/kernel_core/surface_registry/share/rights.rs:32-39`](../src/kernel_core/surface_registry/share/rights.rs#L32-L39 "record")); an owner who releases a surface takes back each right, and a view already mapped stays until its receiver releases it ([`:65-71`](../src/kernel_core/surface_registry/share/rights.rs#L65-L71 "owner_releases")).
6. **W^X holds per page today.** The paging manager refuses a write and execute leaf ([`src/memory/paging/manager/protection/update.rs:37-39`](../src/memory/paging/manager/protection/update.rs#L37-L39 "is_wx_violation")); MkMmap refuses both together ([`src/syscall/microkernel/memory/consts.rs:41-47`](../src/syscall/microkernel/memory/consts.rs#L41-L47 "flags_refused")); MkMprotect never gains execute, nor write on a page that runs ([`src/syscall/microkernel/memory/protect_rule.rs:83-94`](../src/syscall/microkernel/memory/protect_rule.rs#L83-L94 "page_refusal")).
7. **The pieces a MemoryObject needs exist.** Zeroed frames ([`src/memory/frame_alloc/manager/alloc.rs:38`](../src/memory/frame_alloc/manager/alloc.rs#L38 "allocate_zeroed_frame")), mapping into an ASID ([`src/memory/paging/manager/api/mapping_in_asid.rs:31`](../src/memory/paging/manager/api/mapping_in_asid.rs#L31 "map_page_in_asid"), [`:75`](../src/memory/paging/manager/api/mapping_in_asid.rs#L75 "unmap_page_in_asid")), and a shootdown that invalidates on every online CPU ([`src/memory/paging/manager/shootdown/flush.rs:37`](../src/memory/paging/manager/shootdown/flush.rs#L37 "flush_tlb_range_smp")).

## Decision (proposed)

1. **Two new kinds in the capability core.** `KIND_ADDRESS_SPACE` 1 and `KIND_MEMORY` 5 join the two made today, with the rights bits the [rules](0009-memory-objects-rules.md) page lists. A MemoryObject is made under class Memory (bit 4, [`abi/caps.toml:10`](../abi/caps.toml#L10 "MEMORY")); an address space for a child under SpawnBroker, as the object model assigns ([`docs/architecture/07-target-object-model.md:40-43`](../docs/architecture/07-target-object-model.md#L40-L43 "SpawnBroker")).
2. **Execute only from a sealed object.** `KMAP` and `KPRT` give execute only to pages of a MemoryObject that is sealed, and never write with it. A sealed object has no writable mapping and can never get one, so no page that runs has a writable alias in any address space. Code is written into an object, sealed, then mapped to run.
3. **Revocation reaches the page tables.** Every mapping records the slot it was made through. Revoking or deleting a slot unmaps every mapping made through it or through any slot the walk clears, with a TLB shootdown, before the call returns.
4. **Pages cost their maker.** Beside the object count, a process has a page budget: the frames of each MemoryObject it made and the page-table frames of each address space it made count against it until the object is freed.
5. **The core stays pure.** The capability core decides and records; the holder layer performs the unmaps and shootdowns the core reports, under the same lock, as it wakes threads today after a signal.

## Why

Execute from sealed objects only makes W^X a property of each frame across every address space, held where the object is, so a proof of it reads one object and not every page table. Unmapping on revoke makes `Revoke` mean what the object model says it means, that the holder of the parent takes the authority back ([`docs/architecture/07-target-object-model.md:30`](../docs/architecture/07-target-object-model.md#L30 "Revoke")); a mapping is authority. A page budget answers the object model rule that each allocation is charged to its creator ([`:12`](../docs/architecture/07-target-object-model.md#L12 "quota")) without waiting for the Quota object.

## Alternatives

- **W^X as a rule of each leaf entry alone.** Rejected as the whole answer: the leaf rule stays (rules page, W^X 4), and the frame rule is what the objects of the target model need.
- **Unmap lazily, at the next fault.** Rejected: a revoked mapping would stay usable until then, and the TLB keeps it past any page-table edit.
- **Quota objects first** (`Split`, kind 10). Deferred, not rejected: the page budget is the per-process root a Quota object later splits, so the counters do not move.
- **Untyped memory and retype**, as in seL4. Already decided against in favour of a quota-charged heap ([`docs/architecture/15-decisions.md:31`](../docs/architecture/15-decisions.md#L31 "Quota first")).

## Limits

The IOMMU half of a MemoryObject (`DmaMap`) and device MemoryObjects (`KDBR`) come with the device family. This record fixes their one constraint here: a sealed object has no writable DMA mapping either.

## Check it yourself

```
python3 tools/doc_cite/doc_cite.py adr/0009-memory-objects*.md
python3 tools/doc_style/doc_style.py adr/0009-memory-objects*.md
```
