# ADR 0004: the bounds of a staged spawn and the shares it draws from

Part of [ADR 0004](0004-spawn-image-staged-in-frames.md), status proposed,
revised after security review, for a second review. Every bound below is
a pure function of `usable` and constants, in a new pure file beside
[`bounds.rs`](../src/syscall/microkernel/capsule_load/bounds.rs#L27 "ELF_MAX"),
so `kernel_proofs` holds it.

## The class of a caller

Each call is of one class, read from the caps of the caller
([`handle.rs:88`](../src/syscall/microkernel/capsule_load/handle.rs#L88 "starts_children")
reads them the same way):

| Class | Who | Image bound |
|---|---|---|
| broker | holds SpawnBroker: the installer | `IMAGE_BYTES_MAX`, 256 MiB, `IMAGE_PAGES_MAX` pages |
| spawn | holds ProcessSpawn and not SpawnBroker | `OPEN_BYTES_MAX`, 16 MiB, until a later record raises it |
| open | holds neither | `OPEN_BYTES_MAX`, 16 MiB, today `ELF_MAX` |

`MkCapsuleVerify` admits any caller with CoreExec, IPC and Memory
([`mk_proc.rs:68`](../src/syscall/contract/cap_table/mk_proc.rs#L68 "MkCapsuleVerify")),
so every application is at least of the open class. ProcessSpawn is held
by the development Terminal
([`spawn.rs:60`](../src/userspace/capsule_terminal/spawn.rs#L60 "dev_build_caps"))
and by any signed capsule whose manifest asks for it, such as
[`capsule_js`](../userland/capsule_js/Capsule.mk) for `os.exec`. The spawn
class stays at 16 MiB until the tests of conditions 1 to 4 of the
[review](0004-spawn-image-staged-in-frames-review.md) pass on a booted
SMP guest.

## Frames

`usable` is the count of usable frames,
[`total_memory`](../src/memory/phys/allocator/query.rs#L37 "total_memory")
divided by the page size.

| Bound | Value | Meaning |
|---|---|---|
| `STAGE_TOTAL` | `min(131 072, usable / 8)` | staged by all calls at once: at most an eighth of RAM |
| `STAGE_GROUP` | `min(65 536, STAGE_TOTAL / 2)` | staged by one thread group at once, all its threads together |
| `BROKER_SHARE` | `STAGE_GROUP` | reserved for the broker class: `min(IMAGE_PAGES_MAX, STAGE_GROUP)` |
| `OPEN_SHARE` | `min(8 192, STAGE_TOTAL / 4)` | reserved for the open class: two images of 16 MiB, as [`IN_FLIGHT_MAX`](../src/syscall/microkernel/capsule_load/bounds.rs#L78 "IN_FLIGHT_MAX") holds two calls today |
| `SPAWN_SHARE` | `STAGE_TOTAL - BROKER_SHARE - OPEN_SHARE` | the rest, for the spawn class, at least `STAGE_TOTAL / 4` |
| `FRAME_RESERVE` | 4 096 frames, unchanged | [`image_pages.rs:29`](../src/elf/loader/core/image_pages.rs#L29 "FRAME_RESERVE") |

The three shares are carved out of `STAGE_TOTAL`, not capped inside it:
a class draws from its own share alone and never from another, so the
spawn class filling its share leaves the broker and open shares whole.
`STAGE_GROUP` bounds one group within its share.

| RAM | `STAGE_TOTAL` | broker | open | spawn |
|---|---|---|---|---|
| 512 MiB | 16 384 | 8 192 | 4 096 | 4 096 |
| 1 GiB | 32 768 | 16 384 | 8 192 | 8 192 |
| 4 GiB and more | 131 072 | 65 536 | 8 192 | 57 344 |

On 1 GiB the installer stages `compile.elf` (7 280 frames) and not an
image of 256 MiB. Below 512 MiB the open share holds less than one image
of 16 MiB, and such a call is refused ENOMEM.

**The thread group.** Every thread is its own pid, and a budget keyed by
pid let a capsule take it once per thread it started (NKA-2026-052,
[`demand_book.rs:27`](../src/memory/paging/manager/faults/demand_book.rs#L27 "thread group")).
`STAGE_GROUP` is charged to the `tgid` of the caller
([`pcb.rs:39`](../src/process/core/pcb.rs#L39 "tgid")).

## Entries

The books are a fixed table of `STAGE_ENTRIES` = 64 entries, one per call
in flight, each keyed by a token of its call
([teardown](0004-spawn-image-staged-in-frames-teardown.md)); a thread is
in one system call at a time. The entries are reserved per class as the
frames are:

| Class | Entries | Per group |
|---|---|---|
| broker | 4 | 4 |
| open | 8 | 2 |
| spawn | 52 | 8 |

A call that finds no free entry of its class is refused ENOMEM before
anything is copied. A spawn-class capsule needs seven groups to hold all
52 spawn entries and can never take a broker or open entry. An entry stays
taken while its run is zeroed after a kill
([teardown](0004-spawn-image-staged-in-frames-teardown.md)), so dead
groups hold entries of their own class only, and only until the zeroing
ends.

## The rate of open callers

An open caller may start at most `OPEN_RATE` = 8 stages per thread group
per second. The rate is a fixed table of 64 rows of (tgid, second, count);
a row whose second has passed is free again. A ninth stage in the same
second, or a group that finds no row, is refused EAGAIN before any frame
is claimed. A row of a group that ended counts against a new group given
the same tgid until its second passes: the answer is only ever the
stricter one. The broker and spawn classes are not rated: their scans are
bounded by their shares and by the stretch bound of the
[alloc](0004-spawn-image-staged-in-frames-alloc.md) page.
