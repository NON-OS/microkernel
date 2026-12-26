# ADR 0004: what a staged spawn costs, and what it leaves open

Part of [ADR 0004](0004-spawn-image-staged-in-frames.md), status accepted
with conditions after the third security review. A step
number names a step of the [checks](0004-spawn-image-staged-in-frames-checks.md) page.

## Memory the kernel commits per staged spawn

- Kernel heap: the records, at most 430 080 bytes, in the entry from the
  first byte, and while one is copied a piece buffer of its own
  ([`bytes.rs:42`](../src/usercopy/bytes.rs#L42 "take_buffer")). The image
  takes none. All staged calls together hold at most 27 525 120 bytes of
  records. Today one call peaks at 17 440 768 bytes.
- Frames for the call: `ceil(elf_len / 4096)`. `compile.elf` takes 7 280
  on amd64 and 6 833 on arm64; an image at the broker bound takes 65 536.
- Frames kept by the child: its span, as today, at most `IMAGE_PAGES_MAX`,
  taken under a promise.
- No claim and no promise is admitted unless it leaves `FRAME_RESERVE`
  free beyond every promise; ordinary allocations do not honour promises
  ([alloc](0004-spawn-image-staged-in-frames-alloc.md)).
- After a kill, the run of the dead call stays claimed and charged to its
  class and its account until it is zeroed: at most 41 s for 256 MiB on
  one CPU ([teardown](0004-spawn-image-staged-in-frames-teardown.md)).
- The installer, built with its own `nonos-staged-load`, which only the
  stage lane turns on until the flip of the kernel feature turns it on for
  every build: a launcher image read into a mapping of its own, its
  length rounded up to a page, at most `ELF_MAX`, 16 MiB, until that flip
  raises it to 256 MiB, unmapped once the load returns
  ([`mapped.rs:45`](../userland/capsule_installer/src/server/handlers/load_by_name/mapped.rs#L45 "pub(super) fn read"));
  in its heap, the three records at their kernel bounds, at most 397 312
  bytes, a 64 KiB chunk buffer, and for any other sender an image up to
  16 MiB as today. Without that feature it reads as main did, the image of
  a launcher in its heap. Its heap stays 64 MiB
  ([`main.rs:32`](../userland/capsule_installer/src/main.rs#L32 "INSTALLER_HEAP")).

## CPU

- The masked stretches and the time the allocator lock is held are in
  the table of the [alloc](0004-spawn-image-staged-in-frames-alloc.md)
  page; none of the stage grows with the length of the image or the size
  of RAM past its row, and at most one search per class holds the lock at
  a time. Step 12 does: the loader maps the whole image with no yield,
  about 0.3 s of one CPU for 256 MiB. Accepted behind `nonos-staged-load`
  until a later record gives the loader a yield (below).
- The wait of a page fault behind a searcher, at most 128 microseconds, is
  timed by the boot benchmark once the other CPUs run: a second CPU takes
  the lock of the allocator while the boot CPU searches (alloc page).
- Trust checks: no hash of the image beyond the stage; records as today.
- Loader: one shootdown serve per page
  ([`run.rs:61`](../src/elf/loader/core/load_segment/run.rs#L61 "serve_shootdowns")),
  no yield, as today; each page zeroed whole and then filled
  ([`frame_fill.rs:36`](../src/memory/asid_store/frame_fill.rs#L36 "write_bytes")).

## What a hostile caller can do under this decision

- Any program, through the installer: an image over 16 MiB is EPERM
  before a byte is read, unless the program holds SpawnWindow; a load of
  16 MiB or less is charged to its own account and class, rated 8 a
  second there and 8 a second at the installer, which never refuses a
  launcher ([installer](0004-spawn-image-staged-in-frames-installer.md)).
- An open program, at most two entries and `OPEN_SHARE / 2` frames of
  the open share in its account, `Live` and `Dying` together. A thread
  that kills a sibling mid-stage frees no room: the account zeroes its
  own dying runs before it stages again. Two such programs can fill the
  open share; nothing an open program does reaches another share.
- A program with ProcessSpawn: at most 8 spawn entries per account. It
  can start child groups, each with its own account, and together they
  can fill the spawn share and its 52 entries. That is the reach of the
  spawn class, inside its own share: the broker and open shares and
  entries stay whole, and the gate of each class is its own, so a crowd
  of spawn searches never delays a broker or open search.
- A launcher, with images up to 256 MiB: `BROKER_SHARE`, as the person
  starts programs.
- A thread killed in any yield of a staged call: the entry holds the
  records, the run and the promise, and finalize and the drain give each
  back once ([teardown](0004-spawn-image-staged-in-frames-teardown.md)).
- A call left on the path of today in the first release: the bound and
  the cost of today; a kill frees its copies at the teardown.
- A source rewritten during the copy: EFAULT, or the kernel keeps what it
  read; the digest and the loader see only the run.
- Frames free but in no single run: ENOMEM after a bounded search.
- 1 000 stages: no physical address in the tail of a standard image, and
  no more than one idle line a second (alloc page).

## Left open

- Moving `MkProcSpawn`, `MkCapsuleVerify` and the `MkCapsuleLoad` of a
  caller without SpawnBroker into the books, and raising the spawn class
  past 16 MiB: each a later record, after the booted SMP kill tests of
  conditions 1 to 4 of the [third review](0004-spawn-image-staged-in-frames-review-3.md).
- Unsafe code of the change: in the kernel, one new block, the slice over
  the directmap of the run, live while the entry is `Live` and its ticket
  borrowed
  ([`src/syscall/microkernel/capsule_load/stage/run_view.rs:46`](../src/syscall/microkernel/capsule_load/stage/run_view.rs#L46 "unsafe")),
  and the zero of a unit through the one write of the allocator, whose
  proof now names a run of the books
  ([`zeroing.rs:46`](../src/memory/phys/allocator/zeroing.rs#L46 "unsafe")); in the
  installer, two slices over its image mapping
  ([`mapped.rs:76`](../userland/capsule_installer/src/server/handlers/load_by_name/mapped.rs#L76 "unsafe")).
- Splitting a frame shortage of the loader from a malformed image, ENOMEM
  against ENOEXEC: every such refusal is `MemoryAllocationFailed` today
  ([`map_image.rs:68`](../src/elf/loader/core/map_image.rs#L68 "MemoryAllocationFailed"))
  and every load error `ElfLoad`
  ([`load_elf_into_pid.rs:41`](../src/kernel_core/process_spawn/capsule_spawn/runner/install/load_elf_into_pid.rs#L41 "ElfLoad")).
- A yield every `PIECE` of file bytes in the loader, a run of single
  frames where no contiguous run is free, and handing staged frames of
  whole read-only pages to the child: each changes files
  `elf_loader_proofs` mounts, so each is a later record.
