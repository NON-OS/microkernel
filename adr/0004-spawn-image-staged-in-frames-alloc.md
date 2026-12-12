# ADR 0004: the run claimed with its reserve, and the masked time it costs

Part of [ADR 0004](0004-spawn-image-staged-in-frames.md), status proposed,
revised after security review, for a second review. A step number names a
step of the [checks](0004-spawn-image-staged-in-frames-checks.md) page.

## What is wrong with a snapshot

Every taker of the frame allocator runs under one lock with interrupts
off ([`api.rs:30`](../src/memory/phys/allocator/api.rs#L30 "locked")). The
free count is a scan of every bit of the map under that lock
([`count.rs:22`](../src/memory/phys/bitmap/count.rs#L22 "count_free_bits"),
read through [`get_zone_stats`](../src/memory/phys/allocator/query.rs#L21 "get_zone_stats")
by [`phys_total_free_frames`](../src/memory/phys/allocator/api.rs#L62 "phys_total_free_frames")),
and the run search tests one bit per frame from the top of the map
([`contiguous.rs:46`](../src/memory/phys/bitmap/contiguous.rs#L46 "find_contiguous_high")).
A count read and then acted on later is a snapshot: three calls of 5 000
pages each pass `free >= pages + FRAME_RESERVE` with 10 000 frames free,
and their claims leave none. The loader reads the same snapshot before it
takes its frames one by one
([`map_image.rs:65`](../src/elf/loader/core/map_image.rs#L65 "total_free_frames"),
[`image_pages.rs:33`](../src/elf/loader/core/image_pages.rs#L33 "image_admitted"),
[`populate_page.rs:45`](../src/elf/loader/core/load_segment/populate_page.rs#L45 "allocate_frame")).

## The allocator changes

1. **A free counter.** `AllocatorState` gains `free`, changed by every
   set and clear of a bit under the lock, and a `low_water`, the least
   `free` since boot. `get_zone_stats` reads the counter: O(1). A Kani
   harness holds `free == count_free_bits` after any sequence of claims
   and frees.
2. **A promise.** `AllocatorState` gains `promised`: frames promised to a
   load and not yet taken. `phys_promise(pages, keep)` adds `pages` when
   `free - promised - pages >= keep`, else refuses; each frame the loader
   takes under the promise comes off both counts; what is left is given
   back at the end of the load, or by `orphan` if the thread died.
   `map_image.rs` takes the promise where it reads the snapshot today,
   so `elf_loader_proofs`, which mounts it, gains a shim of the promise
   beside its shim of the frame allocator.
3. **A claim with its reserve.** `phys_alloc_contiguous_keeping(pages,
   HIGH, keep)` claims a run only when `free - promised - pages >= keep`,
   checked in the same hold of the lock that sets the bits. The stage
   passes `keep = FRAME_RESERVE`. No stage reserves frames it has not
   claimed, so no interleaving of claims and promises takes `free` below
   `FRAME_RESERVE`.
4. **A word scan in stretches.** The search reads the map one 64-bit word
   at a time: a word of zeros adds 64 free frames to the run, any other
   word ends or starts the run at its leading or trailing zeros. It holds
   the lock for at most `SCAN_WORDS` = 4 096 words (262 144 frames, 1 GiB
   of RAM) at a time, serves shootdowns between stretches and yields
   after every eighth. The candidate run is checked again, word by word,
   in the hold that claims it; if a bit was set meanwhile the search goes
   on below it, at most four times, then answers ENOMEM. Setting and
   clearing the bits of a run go a word at a time too, where
   [`set_bit_range`](../src/memory/phys/bitmap/range.rs#L27 "set_bit_range")
   goes a bit at a time today.
5. **A reported free**, for the [teardown](0004-spawn-image-staged-in-frames-teardown.md)
   page.

## Masked time on a guest with 64 GiB

64 GiB is 16 777 216 frames, a map of 2 MiB, 262 144 words. Every system
call runs with interrupts masked, so the table gives both the time the
allocator lock is held, during which other CPUs wait on it, and the time
between two yields. The rates are a floor for the guest: 2 GB/s to read,
copy or zero, and 1 GB/s for BLAKE3 without vector units.

| Stretch | Work | Lock held, microseconds | Between yields, microseconds |
|---|---|---|---|
| free count | one load | under 1 | under 1 |
| one search stretch | 4 096 words, 32 KiB of map | 16 | 128, for eight |
| claim | recheck and set at most 1 024 words | 8 | 8 |
| stage unit (step 9) | copy and hash 64 KiB | none | 96 |
| zero unit, call or tick | 64 KiB | none | 32 |
| free | clear at most 1 024 words | 4 | 4 |

The whole search of a full map is 64 stretches and 8 yields; a refusal
costs that, never one masked scan of 2 MiB. Before this decision a free
count alone held the lock for 16 777 216 bit reads. The boot benchmark
`stage_masked`, beside the hash suite
([`hashes.rs:47`](../src/sys/bench/suite/hashes.rs#L47 "measure")), times
each stretch on the 64 GiB guest and fails when one exceeds its row.

## The free result

`free_contiguous` can keep the run in quarantine and still answer `Ok`
([`contiguous.rs:102`](../src/memory/phys/allocator/contiguous.rs#L102 "swallow"),
[`quarantine.rs:57`](../src/memory/phys/quarantine.rs#L57 "swallow")), and
can refuse with `DoubleFree`
([`contiguous.rs:97`](../src/memory/phys/allocator/contiguous.rs#L97 "DoubleFree"))
or `RangeBeyondManaged`
([`contiguous.rs:93`](../src/memory/phys/allocator/contiguous.rs#L93 "RangeBeyondManaged")).
The books free through a new `phys_free_contiguous_reported`, the same
free that answers `Freed`, `Kept` or `Refused(error)`:

| Answer | Books | Serial line |
|---|---|---|
| `Freed` | the entry released | none |
| `Kept` | the entry released: the frames belong to the quarantine now, and they hold zeros | `[STAGE] run kept by quarantine phys=P pages=N` |
| `Refused(e)` | the entry released, and `N` added to `STAGE_LOST`, never charged again | `[STAGE] free refused E phys=P pages=N lost=L` |

A refused free means the books and the allocator disagree, which no path
of this design makes; the line says so on every machine it happens on,
and the run, already zeroed, exposes nothing.
