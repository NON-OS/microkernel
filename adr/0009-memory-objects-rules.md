# ADR 0009, rules: rights, mappings, W^X, revocation, the budget

Part of [ADR 0009](0009-memory-objects.md), status accepted. Everything on this page is proposed unless it cites main.

## Rights

Rights are the 16 bits of `Cap` ([`src/capabilities/core/types.rs:58`](../src/capabilities/core/types.rs#L58 "rights")). A copy takes a subset, as for every kind.

| Kind | Bit 0 | Bit 1 | Bit 2 | Bit 3 | Bit 4 |
|---|---|---|---|---|---|
| MemoryObject (5) | `Map`: map to read, or to run once sealed | `MapWrite`: map to write | `Seal` | `Read`: the kernel reads its bytes for the holder (measurement) | `DmaMap` (device family) |
| AddressSpace (1) | `Map` | `Unmap` | `Protect` | `Copy` (into it) | `Start` |

The root capability `KMEM` and `KASN` return holds every right of its kind, as `make` gives today ([`src/capabilities/core/make.rs:45-46`](../src/capabilities/core/make.rs#L45-L46 "every right")).

## Permissions

`perms` of `KMAP` and `KPRT` is bit 0 read, bit 1 write, bit 2 execute, as the loader page fixes ([`docs/architecture/migration/elf-loading-design.md:39`](../docs/architecture/migration/elf-loading-design.md#L39 "perms")). Any other bit set, write with execute, or no bit set is EINVAL.

## The mapping record

A mapping is one row: the address space, the first virtual page, the page count, the object, the first page in it, the permissions, and the slot (`SlotRef`) the object capability was named through. Rows live in the capability core beside the derivation index, so the walk that clears a slot finds its rows without leaving the core.

- A row is made by `KMAP` and removed by `KUNM`, by revocation, by deletion of its slot, or when its address space is freed.
- A `KMOV` of a slot moves its rows with it; a `KCPY` makes no row.
- Rows are bounded: at most `MAPPINGS` (proposed 16,384) in all, and a call past it is ENOMEM before anything is mapped.
- A range of an address space is in at most one row: `KMAP` over a mapped page is EINVAL, as MkMmap refuses today ([`src/syscall/microkernel/memory/va/map_fresh.rs:30-32`](../src/syscall/microkernel/memory/va/map_fresh.rs#L30-L32 "mapped")).

## W^X

1. `KMAP` with write needs `MapWrite` on the object capability and an unsealed object.
2. `KMAP` with execute needs a sealed object. With read alone it needs `Map`.
3. `KPRT` never adds execute to a row of an unsealed object and never adds write to a row of a sealed one. On an address space that has started it only removes permissions, unless the caller holds the space of its own process, as the surface page says ([`docs/architecture/08-target-syscall-surface-calls.md:68`](../docs/architecture/08-target-syscall-surface-calls.md#L68 "as_protect")).
4. The paging manager keeps its own refusal ([`src/memory/paging/manager/protection/update.rs:37-39`](../src/memory/paging/manager/protection/update.rs#L37-L39 "is_wx_violation")), so a leaf with both bits is refused twice over.

Together these hold the invariant the proofs state: for every frame, if any row maps it to run, no row maps it to write.

## Sealing

`KSEL` needs `Seal`. It is one way: a sealed object never unseals. It removes every row of the object that has write, with its shootdown, then sets the seal, all under the core lock, so no `KMAP` with write can land between the two. A second `KSEL` is a no-op that succeeds. Read-only rows stay.

## Revocation and deletion

1. `KRVK` and `KDEL` clear slots in the core as today. Proposed: each slot cleared also yields its rows.
2. The holder layer unmaps each row with `unmap_page_in_asid` and flushes the range on every CPU with `flush_tlb_range_smp` ([`src/memory/paging/manager/shootdown/flush.rs:37-53`](../src/memory/paging/manager/shootdown/flush.rs#L37-L53 "broadcast")) before the call returns. No new row can name a cleared slot, so the set to unmap is closed when the core step ends.
3. An object is freed when no slot names it and no row maps it; the sweep that frees objects today learns the second condition ([`src/capabilities/core/objects.rs:20-21`](../src/capabilities/core/objects.rs#L20-L21 "sweep")). Its frames go back zeroed to the frame allocator.
4. Freeing an address space removes its rows; the objects stay while a slot names them.

## The page budget

`Quota` gains a page count by pid beside the object count ([`src/capabilities/core/quota.rs:46-51`](../src/capabilities/core/quota.rs#L46-L51 "Quota")). `KMEM` of `pages` adds `pages`; `KASN` adds the page-table frames the space takes as they are made. The charge stays with the maker until the object is freed, as objects are charged today ([`src/capabilities/core/quota.rs:18-21`](../src/capabilities/core/quota.rs#L18-L21 "counts against")). Proposed limits: 16,384 pages (64 MiB) for a process, 262,144 pages (1 GiB) for one holding RegisterService; both are open questions on the [plan](0009-memory-objects-plan.md) page.

## The calls

| Call | Needs | Refused with |
|---|---|---|
| `KMEM(quota, pages, flags)` | class Memory in the mask; `quota` 0 (the budget of the caller) until Quota objects land | EINVAL: `pages` 0 or over the ABI limit, `flags` not 0. EAGAIN: the object count or page budget spent, as `KNEW` answers a spent quota ([`src/syscall/microkernel/capability/refusal.rs:66`](../src/syscall/microkernel/capability/refusal.rs#L66 "Quota")). ENOSPC: no object index free. ENOMEM: no frames |
| `KSEL(m)` | `Seal` on `m` | EBADF: not a MemoryObject |
| `KASN(quota)` | class SpawnBroker | EAGAIN, ENOSPC as for `KMEM`; ENOMEM: no ASID or page-table frame |
| `KMAP(as, va, m, offset, pages, perms)` | `Map` on `as`; the W^X rules on `m` | EINVAL: unaligned, out of the user range, past the end of `m`, already mapped. EPERM: a missing right or a W^X rule |
| `KUNM(as, va, pages)` | `Unmap` on `as` | EINVAL: the range is not exactly whole rows |
| `KPRT(as, va, pages, perms)` | `Protect` on `as`; the W^X rules | EINVAL: not whole rows. EPERM: a rule above |
| `KACP(as, dst, src, len)` | `Copy` on `as`; ForeignExec unless the space is a child not yet started | EFAULT: a source or destination page not mapped or not writable in its row |

Every refusal is found before anything is written. An error is a value; no input from ring 3 can panic the kernel.
