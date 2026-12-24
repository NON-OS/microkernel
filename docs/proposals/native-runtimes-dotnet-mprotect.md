# .NET: MkMprotect, a call that changes the protection of a page

The kernel call two of the .NET gaps needed, from its design to its code; part of [.NET: NativeAOT, with its runtime built for NONOS](native-runtimes-dotnet.md).

## MkMprotect: a call that changes the protection of a page

Kernel ops are a trust path; this call was a design for review and is now
code. Two of the [N4 gaps](native-runtimes-dotnet-probe.md#n4-the-gaps-and-their-answers) needed it: the cookie page of the program image
and the `PROT_NONE` half of the fallback barrier. MkMmap refuses a fixed
range over a mapped page
([`mmap.rs:78`](../../src/syscall/microkernel/memory/mmap.rs#L78 "any_mapped")).
MkMmap maps a `PROT_NONE` page with its frame and without the user bit
([`perms.rs:26`](../../src/syscall/microkernel/memory/perms.rs#L26 "page_permissions")),
so a touch from the program faults.

- **The call.** MkMprotect(addr, len, prot) on the pages of the calling
  process, with the Memory capability: page-aligned `addr`, `len` rounded
  up to pages and at most the bound of MkMmap, `prot` of read, write and
  execute only.
- **Refusals, before any page changes**, in the order of Linux
  ([`protect_rule.rs:54`](../../src/syscall/microkernel/memory/protect_rule.rs#L54 "call_pages")):
  an unaligned address, an unknown bit or write with execute `EINVAL`; a
  length of 0 answers 0; a range that wraps or leaves user space or a page
  not mapped `ENOMEM`. Then each page
  ([`protect_rule.rs:87`](../../src/syscall/microkernel/memory/protect_rule.rs#L87 "page_refusal")):
  execute gained by a page that is not executable now, write asked of a
  page that is executable now, write on the RELRO span the loader sealed,
  the clock page, a frame the surface registry holds, a device window or a
  huge page: `EACCES`. So no page holds code written at run time (a JIT
  stays the subject of its own ADR).
- **The change.** The frames stay; each page gets the new permissions and
  keeps the memory type of its leaf and of its record, and its record, on
  the frame it was judged on, or the walk stops there and the call answers
  `ENOMEM`
  ([`reprotect_in_asid.rs:37`](../../src/memory/paging/manager/mapping/reprotect_in_asid.rs#L37 "reprotect_in_asid")),
  with one TLB round at the end. `PROT_NONE` keeps the frame and clears the
  user bit, so a touch faults. Image pages are private copies made at load
  ([`run.rs:63`](../../src/elf/loader/core/load_segment/run.rs#L63 "populate_page")),
  so a writable cookie page changes no other process.
- **One change at a time.** The check and the change run under a lock of
  the address space, which MkMunmap takes too, and MkMmap from the check of
  its range to the end of the rollback of a failed map
  ([`space_lock.rs:69`](../../src/syscall/microkernel/memory/space_lock.rs#L69 "hold_own"),
  [`munmap.rs:65`](../../src/syscall/microkernel/memory/munmap.rs#L65 "hold_own"),
  [`mmap.rs:66`](../../src/syscall/microkernel/memory/mmap.rs#L66 "hold_own")),
  so no frame is unmapped and mapped again writable between the check of a
  page and its change. The interleaving model of the kernel proofs
  (`mprotect_rule/model.rs`) finds the race without it. The lock is the
  slot the exact ASID of the space claims, so a call of one process never
  waits behind the walk of another, and a waiter takes the interrupts of
  its CPU between tries
  ([`space_lock.rs:104`](../../src/syscall/microkernel/memory/space_lock.rs#L104 "take_pending_interrupts")).
- **The RELRO span.** The loader records the span it sealed on the
  address space
  ([`relro.rs:78`](../../src/elf/loader/core/relro.rs#L78 "note_relro_in_asid")),
  MkMunmap trims it
  ([`src/syscall/microkernel/memory/munmap.rs:77`](../../src/syscall/microkernel/memory/munmap.rs#L77 "trim_relro_in_asid")),
  and the record goes with the address space.
- **The barrier.** The round selects the CPUs that run the address space
  and waits for each acknowledgement
  ([`round.rs:51`](../../src/memory/paging/manager/shootdown/round.rs#L51 "select(asid)"),
  [`round.rs:61`](../../src/memory/paging/manager/shootdown/round.rs#L61 "wait_for_acks")),
  which is what the fallback of `FlushProcessWriteBuffers` asks of
  `mprotect`. On x86 each acknowledgement follows the interrupt on that CPU;
  other machines are not claimed, and `membarrier` stays `ENOSYS`.
- **The C library.** `__nonos_mprotect`
  ([`protect.c:33`](../../userland/nonos_musl/overlay/src/nonos/protect.c#L33 "__nonos_mprotect"))
  asks MkMprotect and keeps its table of ranges in step, the range marked
  kept after an `ENOMEM` that may follow a change in part; execute on a
  range it mapped `PROT_NONE` is still a fresh mapping.
- **Proof.** The refusals as a pure function with host proofs; the fake
  kernel of `userland/nonos_musl/test/fake` for the C library side; the
  attempts of `capsule_attack`; a booted run of `dotnet-hello` on more than
  one core is the guest job.
