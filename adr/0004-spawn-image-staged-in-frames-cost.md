# ADR 0004: what a staged spawn costs, and what it leaves open

Part of [ADR 0004](0004-spawn-image-staged-in-frames.md), status proposed.
A step number names a step of the [checks](0004-spawn-image-staged-in-frames-checks.md) page.

## Memory the kernel commits per spawn

- Kernel heap: the records, at most 401 408 bytes, and while one record is
  copied a piece buffer of its own
  ([`bytes.rs:42`](../src/usercopy/bytes.rs#L42 "take_buffer")): the trailer
  (`TRAILER_MAX` is 260 KiB) takes one of up to 262 144 bytes. Peak about
  663 552 bytes per call. The image takes none: step 8 copies into the run.
  Today the same piece buffer comes on top of `CALL_MAX`, a peak of
  17 440 768 bytes.
- Frames for the call: `ceil(elf_len / 4096)`. `compile.elf` takes 7 280
  on amd64 and 6 833 on arm64; an image at the bound takes 65 536.
- Frames kept by the child: its span, as today, at most `IMAGE_PAGES_MAX`.
- At the bound on a machine with 4 GiB or more, one spawn peaks at 131 072
  frames, 512 MiB, and the staged frames of all calls stay within
  `STAGE_TOTAL`, an eighth of RAM. Neither step 6 nor the loader leaves
  fewer than `FRAME_RESERVE` frames free.

## CPU held with interrupts masked

- Stage and zeroing: at most one `SERVE_UNIT` of copy and hash, or of
  zeroing, between shootdown serves, and one `PIECE` between yields, for
  any length (steps 8 and 12).
- Trust checks: no hash of the image at all; the records are bounded as
  today.
- Loader: one shootdown serve per page
  ([`run.rs:59`](../src/elf/loader/core/load_segment/run.rs#L59 "serve_shootdowns")),
  no yield, as today. Each page is zeroed whole and then filled
  ([`frame_fill.rs:36`](../src/memory/asid_store/frame_fill.rs#L36 "write_bytes")),
  and the span is at most `IMAGE_PAGES_MAX` pages today and under this
  decision, so the pages handled without a yield do not change. What grows
  is the file bytes copied into those pages, from at most 16 MiB to at most
  256 MiB: at most one extra 4 KiB copy per page. The loader runs only for
  an image that passed the trust checks of its form, so an unsigned image
  never reaches it.

## What a hostile or corrupt image can do under this decision

- A length of 0 or over its bound for the caller: EINVAL, nothing reserved.
- An application that holds neither SpawnBroker nor ProcessSpawn, with any
  image up to 16 MiB, unsigned or corrupt: its pages of frames for one
  copy and one hash, then EACCES. All such callers together hold at most
  `STAGE_OPEN`, 32 MiB, the bound of today in kernel heap, and cannot
  reach the rest of `STAGE_TOTAL`.
- A caller that holds either capability, with any image up to 256 MiB,
  unsigned or corrupt: up to `STAGE_GROUP` frames for its thread group,
  whatever number of threads it runs, and with other groups it starts
  up to `STAGE_TOTAL`, an eighth of RAM, then EACCES. Looping at the bound,
  such a caller can keep that eighth staged nearly all the time; frame
  allocations elsewhere still find the other seven eighths, less what is
  in use, and large stages by others are refused ENOMEM while it does. The
  memory the caller holds of its own is no limit on this, since the budget
  is shared and the cost falls on other processes. This is the residual
  risk the review weighs.
- A source unmapped or rewritten during the copy: EFAULT, or the kernel
  keeps what it read; the digest and the loader see only the run.
- Frames free but in no single run: ENOMEM; the caller may try again.

## Left to the review

- Whether ProcessSpawn is enough for the 256 MiB bound, or only
  SpawnBroker, with ProcessSpawn kept at `OPEN_BYTES_MAX`. The second
  bounds a capsule that starts children to 16 MiB unsigned per call and
  leaves a native toolchain to start through the installer.
- New unsafe code: one slice over the directmap of the run, live for the
  call, with the run never lent, mapped to a user or freed before the
  slice ends.
- Splitting a frame shortage of the loader from a malformed image, ENOMEM
  against ENOEXEC. Every such refusal is `ElfError::MemoryAllocationFailed`
  today ([`map_image.rs:67`](../src/elf/loader/core/map_image.rs#L67 "MemoryAllocationFailed"),
  [`populate_page.rs:45`](../src/elf/loader/core/load_segment/populate_page.rs#L45 "MemoryAllocationFailed"))
  and every load error becomes `SpawnError::ElfLoad`
  ([`load_elf_into_pid.rs:37`](../src/kernel_core/process_spawn/capsule_spawn/runner/install/load_elf_into_pid.rs#L37 "ElfLoad")).
  The split needs a new `ElfError` variant in `map_image.rs`, which
  `elf_loader_proofs` mounts, and a new `SpawnError` arm, so it is a
  later record and not part of this one.
- A yield every `PIECE` of file bytes in the loader. It touches
  `load_segment/run.rs`, which `elf_loader_proofs` mounts, and needs a
  shim beside [`smp.rs:4`](../userland/elf_loader_proofs/src/smp.rs#L4 "serve_shootdowns");
  the pid exists by then, so its safety is a question of its own.
- A run of single frames where no contiguous run is free. It changes the
  loader input from `&[u8]` and every file the loader proofs mount, so it
  is a later record, taken only if ENOMEM from fragmentation is seen.
- Handing staged frames of whole read-only pages to the child instead of
  copying them.

