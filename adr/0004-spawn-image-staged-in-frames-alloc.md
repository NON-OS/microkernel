# ADR 0004: the run claimed with its reserve, and the masked time it costs

Part of [ADR 0004](0004-spawn-image-staged-in-frames.md), status accepted
with conditions after the third security review. A step
number names a step of the [checks](0004-spawn-image-staged-in-frames-checks.md) page.

## What is wrong with a snapshot

Every taker of the frame allocator runs under one lock with interrupts
off ([`api.rs:32`](../src/memory/phys/allocator/api.rs#L32 "locked")). The
free count was a scan of every bit of the map under that lock, and is
now a counter ([`view.rs:68`](../src/memory/phys/bitmap/view.rs#L68 "set"),
read by [`phys_total_free_frames`](../src/memory/phys/allocator/api.rs#L92 "phys_total_free_frames")),
and the run search tested one bit per frame, and now reads a word
([`word_scan.rs:68`](../src/memory/phys/bitmap/word_scan.rs#L68 "scan_high")).
A count read and acted on later is a snapshot: three calls of 5 000 pages
each pass `free >= pages + FRAME_RESERVE` with 10 000 frames free. The
loader reads the same snapshot, one load at a time under its lock, and
takes its frames under a promise, so a stage claim cannot take them ([`map_image.rs:66`](../src/elf/loader/core/map_image.rs#L66 "total_free_frames"),
[`populate_page.rs:47`](../src/elf/loader/core/load_segment/populate_page.rs#L47 "promise.frame")).

## The allocator changes

1. **A free counter.** `AllocatorState` gains `free`, changed by every
   set and clear of a bit under the lock, and `low_water`, the least ([kept beside `promised`](0004-spawn-image-staged-in-frames-books-run.md#the-low-water-and-the-idle-line))
   `free` since boot. `get_zone_stats` reads the counter: O(1). A Kani
   test rig holds `free == count_free_bits` after any sequence.
2. **A promise.** `AllocatorState` gains `promised`, frames promised to
   a load and not yet taken. `phys_promise(pages, keep)` adds `pages`
   only when `promised + pages + keep`, summed with checked adds, is at
   most `free`; a sum that overflows refuses. No subtraction of `free`
   and `promised` is ever made, so no wrap admits anything. Each frame
   the loader takes under the promise comes off both counts; the rest is
   given back at the end of the load, or, for a staged load, at its claim ([when a staged call makes it](0004-spawn-image-staged-in-frames-books.md#the-promise-of-a-run)). A promised take
   that finds no frame is `MemoryAllocationFailed`, ENOEXEC as every load
   error, and the rest of the promise is given back. `elf_loader_proofs`,
   which mounts `map_image.rs`, gains a shim of the promise.
3. **A claim with its reserve.** `phys_alloc_contiguous_keeping(pages,
   HIGH, keep)` claims a run only when `promised + pages + keep <= free`,
   by the same checked sums, in the hold of the lock that sets the bits,
   and only when no frame of the run lies in a quarantine hold or lend,
   asked in the same hold as the free path asks it today
   ([`src/memory/phys/allocator/free_run.rs:91`](../src/memory/phys/allocator/free_run.rs#L91 "swallow")).
   The stage passes `keep = FRAME_RESERVE`.
4. **A word scan in stretches.** The search reads the map one 64-bit word
   at a time, holds the lock for at most `SCAN_WORDS` = 4 096 words
   (262 144 frames) at a time, serves shootdowns between stretches and
   yields after every eighth. The candidate is checked again in the hold
   that claims it; if a bit was set meanwhile the search goes on below
   it, at most four times, then answers ENOMEM. Setting and clearing the
   bits of a run go a word at a time too, where
   [`set_bit_range`](../src/memory/phys/bitmap/range.rs#L28 "set_bit_range")
   goes a bit at a time today. Only the holder of the search gate of its
   class searches (bounds page).
5. **A reported free**, below.

**The scope of the reserve.** Ordinary allocations do not honour
promises: a page fault, and every frame taken outside a promise, take
from `free` as today, so `free` can fall below `promised` and below
`FRAME_RESERVE`. What holds, as `reserve_tests.rs` and `reserve_kani.rs`
states: no stage claim and no promise is admitted unless it leaves
`FRAME_RESERVE` free beyond every promise outstanding at that moment.

## Masked time on a guest with 64 GiB

64 GiB is 16 777 216 frames, a map of 262 144 words. System calls run
with interrupts masked; the table gives the time the allocator lock is
held and the time between two yields, at 2 GB/s to read, copy or zero, 1 GB/s
for BLAKE3.

| Stretch | Work | Lock held, microseconds | Between yields, microseconds |
|---|---|---|---|
| free count | one load | under 1 | under 1 |
| one record (step 5) | copy at most 260 KiB | none | 130 |
| one search stretch | 4 096 words, 32 KiB of map | 16 | 128, for eight |
| claim | recheck, quarantine asked, set at most 1 024 words | 8 | 8 |
| stage unit (step 9) | copy and hash 64 KiB | none | 96 |
| zero unit, call or tick | 64 KiB | none | 32 |
| free | clear at most 1 024 words | 4 | 4 |

The lock, a `spin::Mutex`
([`api.rs:26`](../src/memory/phys/allocator/api.rs#L26 "ALLOCATOR")), is
not fair: a searcher can take it again after a stretch ahead of a page
fault spinning on another CPU. So a page fault waits at most 8 x 16 = 128
microseconds per searching class, the window between two yields; in the
first release the installer alone searches (C3, [fourth review](0004-spawn-image-staged-in-frames-review-4.md)).
The boot benchmark `stage_masked` ([`hashes.rs:47`](../src/sys/bench/suite/hashes.rs#L47 "measure")) times each row on
the 64 GiB guest, and that wait with one searcher holding the gate over a map
with no free run; it fails past the row or past 128. A search of fewer than 8
holds, a guest under 8 GiB, times less than a window: `uncalibrated`.

## The free result

`free_contiguous` can keep the run in quarantine and answer `Ok`
([`src/memory/phys/quarantine.rs:68`](../src/memory/phys/quarantine.rs#L68 "swallow")),
or refuse with `DoubleFree` ([`src/memory/phys/allocator/free_run.rs:67`](../src/memory/phys/allocator/free_run.rs#L67 "DoubleFree"))
or `RangeBeyondManaged`
([`free_run.rs:59`](../src/memory/phys/allocator/free_run.rs#L59 "RangeBeyondManaged")).
The books free through the reported free of a run they zeroed ([books](0004-spawn-image-staged-in-frames-books-run.md#the-free-of-a-run)), which answers
`Freed`, `Kept` or `Refused(error)`.

| Answer | Books | Serial line |
|---|---|---|
| `Freed` | the entry released | none |
| `Kept` | the entry released; the frames belong to the quarantine | `[STAGE-INTEGRITY] run kept by quarantine pages=N spawn=C measurement=M` |
| `Refused(e)` | the entry released, `N` added to `STAGE_LOST` | `[STAGE] free refused E pages=N lost=L` |

A hold means a device may have written the image after its measure
([`quarantine.rs:17`](../src/memory/phys/quarantine.rs#L17 "device")).
The claim refuses held frames, and `spawn_measured` asks again after the
map and before the child first runs, by a new `reaches(start, len)` under
the quarantine lock ([`src/memory/phys/quarantine.rs:39`](../src/memory/phys/quarantine.rs#L39 "HELD")):
a held frame ends the child before its first instruction, ENOEXEC, with
`[STAGE-INTEGRITY] run held before start pages=N measurement=M`. A later
`Kept` is a run reached while its child ran: an integrity line too.

## Serial lines

No `[STAGE]` line carries a physical address on an image without
`capsule-serial-debug`: the standard image keeps its console in the tail
`MkLogTail` hands to a holder of AttestRead
([`tail.rs:18`](../src/sys/serial/tail.rs#L18 "MkLogTail")). The line
`[STAGE] idle free=F low=L entries=0` ([with `lost=`](0004-spawn-image-staged-in-frames-books-run.md#the-low-water-and-the-idle-line)) prints at most once a second, so
stages cannot push older lines out of the 64 KiB tail
([`tail.rs:30`](../src/sys/serial/tail.rs#L30 "CAPACITY")).
