# ADR 0004: the checks of a staged spawn, in order

Part of [ADR 0004](0004-spawn-image-staged-in-frames.md), status proposed.

## Bounds

`usable` is the count of usable frames,
[`total_memory`](../src/memory/phys/allocator/query.rs#L37 "total_memory")
divided by the page size. Every bound below is a pure function of
`usable` and constants, in a new pure file beside `bounds.rs`.

| Bound | Value | Meaning |
|---|---|---|
| `OPEN_BYTES_MAX` | 16 MiB, today `ELF_MAX` | the image bound for a caller that holds neither SpawnBroker nor ProcessSpawn |
| `IMAGE_BYTES_MAX` | 256 MiB, `IMAGE_PAGES_MAX` pages | the image bound for a caller that holds either |
| `STAGE_TOTAL` | `min(131 072, usable / 8)` frames | staged by all calls at once: at most an eighth of RAM, the share [`second_region_size`](../src/memory/heap/manager/sizing.rs#L22 "second_region_size") gives the heap |
| `STAGE_GROUP` | `min(65 536, STAGE_TOTAL / 2)` frames | staged by one thread group at once, all its threads together |
| `STAGE_OPEN` | `min(8 192, STAGE_TOTAL)` frames | staged at once by all callers that hold neither capability: two images at 16 MiB, as today [`IN_FLIGHT_MAX`](../src/syscall/microkernel/capsule_load/bounds.rs#L78 "IN_FLIGHT_MAX") holds two calls |
| `STAGE_GROUPS_MAX` | 64 slots | thread groups with frames staged at once |
| `FRAME_RESERVE` | 4 096 frames, unchanged | [`image_pages.rs:29`](../src/elf/loader/core/image_pages.rs#L29 "FRAME_RESERVE") |
| `CALL_MAX` | 401 408 bytes: the records alone | `bounds.rs` |

On a machine with 1 GiB of RAM, `STAGE_TOTAL` is about 32 768 frames
(128 MiB) and `STAGE_GROUP` about 16 384 (64 MiB): `compile.elf` fits,
an image at 256 MiB does not. Both reach their caps of 131 072 and 65 536
frames from 4 GiB of RAM.

**The thread group.** Every thread is its own pid, and a budget keyed by
pid let a capsule take it once per thread it started (NKA-2026-052,
[`demand_book.rs:27`](../src/memory/paging/manager/faults/demand_book.rs#L27 "thread group")).
`STAGE_GROUP` is therefore charged to the `tgid` of the caller
([`pcb.rs:39`](../src/process/core/pcb.rs#L39 "tgid")), shared by all its
threads. The books are a fixed table of `STAGE_GROUPS_MAX` slots of
(group, frames), on the model of
[`MAX_TRACKED`](../src/memory/paging/manager/faults/demand_book.rs#L36 "MAX_TRACKED")
but simpler: every stage gives its frames back on every return path, so a
slot whose count falls to 0 is free at once, and no frame counted in it
outlives the call. A group that finds no slot free is refused with ENOMEM
before anything is copied; no overflow budget is needed, since a full
table admits nothing.

**Who may stage a large image.** `MkCapsuleVerify` admits any caller with
CoreExec, IPC and Memory
([`mk_proc.rs:68`](../src/syscall/contract/cap_table/mk_proc.rs#L68 "MkCapsuleVerify")),
which every application holds, and checks no more, while `MkCapsuleLoad`
asks for SpawnBroker or ProcessSpawn
([`handle.rs:88`](../src/syscall/microkernel/capsule_load/handle.rs#L88 "starts_children"))
and `MkProcSpawn` for ProcessSpawn. Every form therefore applies one rule:
an image over `OPEN_BYTES_MAX` is refused unless the caller holds
SpawnBroker or ProcessSpawn, and a stage by a caller that holds neither
also counts against `STAGE_OPEN`. An application that starts nothing
keeps what it has today: 16 MiB per call and 32 MiB in all callers like
it, now in frames rather than kernel heap.

## The checks, in the order the kernel makes them

1. The request is read: EFAULT.
2. The form word and, for the release form, no certificate: EINVAL.
   `MkCapsuleLoad` first asks SpawnBroker or ProcessSpawn: EPERM.
3. Every length against its bound, and the image not 0 and at most
   `IMAGE_BYTES_MAX`: EINVAL, before anything is reserved.
4. An image over `OPEN_BYTES_MAX` from a caller that holds neither
   SpawnBroker nor ProcessSpawn: EINVAL, the answer such a caller gets
   today, before anything is reserved.
5. The heap reservation of the records, by the rule of `hold.rs` with the
   image left out: ENOMEM.
6. The frame reservation of the image, `pages = ceil(elf_len / 4096)`,
   all taken under one lock of the books or none: a slot for the group;
   the frames of the group plus `pages` at most `STAGE_GROUP`; those of
   all calls plus `pages` at most `STAGE_TOTAL`; for a caller with neither
   capability, those of all such callers plus `pages` at most
   `STAGE_OPEN`; and
   [`total_free_frames`](../src/memory/frame_alloc/manager/stats.rs#L28 "total_free_frames")
   at least `pages + FRAME_RESERVE`. Any one fails: ENOMEM, nothing
   copied. Given back on every return path.
7. The records are copied as today: EINVAL, EFAULT, ENOMEM.
8. The image is staged. `validate_user_read` over the whole range: EFAULT.
   One run of `pages` frames from `alloc_contiguous` with `AllocFlags::HIGH`
   and not `AllocFlags::ZERO`, as the heap takes its second region
   ([`init.rs:51`](../src/memory/heap/manager/init.rs#L51 "alloc_contiguous")):
   `HIGH` searches from the top
   ([`contiguous.rs:39`](../src/memory/phys/allocator/contiguous.rs#L39 "HIGH")),
   so the run leaves the low memory a `DMA32` run needs, and `ZERO` would
   zero the whole run inside the allocator lock
   ([`contiguous.rs:62`](../src/memory/phys/allocator/contiguous.rs#L62 "ZERO")).
   None free, or no directmap address for it: ENOMEM. Then the image is
   copied one [`SERVE_UNIT`](../src/smp/serve.rs#L48 "SERVE_UNIT") (64 KiB)
   at a time: `copy_from_user` of the unit into the run, a fault giving
   EFAULT; the unit hashed as it now lies in the run, never as it lies in
   user memory; TLB shootdowns served; and the CPU yielded after every
   `PIECE` (256 KiB), as `read_blob` yields today
   ([`copy.rs:85`](../src/syscall/microkernel/capsule_load/copy.rs#L85 "yield_now")).
   So no masked stretch copies or hashes more than 64 KiB, and none runs
   past 256 KiB without a yield, whatever the length of the image.
9. The stage yields a `MeasuredImage`: the staged bytes and their digest,
   `blake3::hash` of them, the value `measure` returns. Its fields are
   private, and it has two constructors only: the stage of step 8, and
   `MeasuredImage::of(bytes)`, which calls
   [`measure`](../src/security/capsule_attest/measure.rs#L26 "measure").
   The slice and the digest can only be made together, so the image
   checked is the image run.
10. The trust checks run unchanged on `image.digest()`, with the errnos of
    `proc_spawn/errno.rs` and `capsule_load/errno.rs`; nothing hashes the
    image again (see the sites below).
11. The loader runs unchanged on `image.bytes()`. Its errnos do not
    change: every load error stays ENOEXEC
    ([`errno.rs:40`](../src/syscall/microkernel/proc_spawn/errno.rs#L40 "ERRNO_NOEXEC")).
12. On return, spawned or refused, the copied pages of the run are zeroed,
    one `SERVE_UNIT` at a time with shootdowns served between units and a
    yield after every `PIECE`, as in step 8, since `free_contiguous` does
    not zero
    ([`contiguous.rs:101`](../src/memory/phys/allocator/contiguous.rs#L101 "Swallowed")).
    Then the run is freed and both reservations are given back. The child
    keeps only its own frames.

## Where the digest comes from

Every path that hashes the image takes a `MeasuredImage` in place of a
bare `&[u8]` and stops measuring:

- `preflight::run` reads `image.digest()` in place of
  [`preflight.rs:54`](../src/kernel_core/process_spawn/capsule_spawn/runner/preflight.rs#L54 "measure"),
  and install reads `image.bytes()` in place of
  [`verified.rs:71`](../src/kernel_core/process_spawn/capsule_spawn/runner/verified.rs#L71 "elf").
  `spawn_verified` keeps its signature for the 154 builders of
  `CapsuleSpecVerified` (the capsules baked into the kernel, such as
  [`ramfs_capsule/spawn.rs:59`](../src/fs/ramfs_capsule/spawn.rs#L59 "spawn_verified")
  and [`vfs_capsule/spawn.rs:76`](../src/fs/vfs_capsule/spawn.rs#L76 "spawn_verified")):
  it makes `MeasuredImage::of(spec.elf)` once, one hash as today, and
  calls a measured entry that never reads `spec.elf` again. The system call
  forms call the measured entry with the staged image.
- `local_proof`, `release_child` and `copy_child` take the image in place
  of `elf` and read its digest in place of their calls to `measure`.
- `MkCapsuleVerify` calls `verify_with_publisher_measured` in place of
  `verify_with_publisher`, and `verify_capsule_digest`
  ([`capsule_attest/verify.rs:44`](../src/security/capsule_attest/verify.rs#L44 "verify_capsule_digest"))
  in place of `verify_capsule_attestation`, both with the staged digest.
  It hashes the image once, in the stage, where today it hashes it twice
  with no yield.

