# ADR 0004: what a staged spawn costs, and what it leaves open

Part of [ADR 0004](0004-spawn-image-staged-in-frames.md), status proposed,
revised after security review, for a second review. A step number names a
step of the [checks](0004-spawn-image-staged-in-frames-checks.md) page.

## Memory the kernel commits per spawn

- Kernel heap: the records, at most 401 408 bytes, owned by the entry of
  the call, and while one record is copied a piece buffer of its own
  ([`bytes.rs:42`](../src/usercopy/bytes.rs#L42 "take_buffer")): peak
  about 663 552 bytes per call. The image takes none. Today the peak is
  17 440 768 bytes.
- Frames for the call: `ceil(elf_len / 4096)`. `compile.elf` takes 7 280
  on amd64 and 6 833 on arm64; an image at the broker bound takes 65 536.
- Frames kept by the child: its span, as today, at most `IMAGE_PAGES_MAX`,
  taken under a promise.
- No claim and no promise leaves fewer than `FRAME_RESERVE` frames free
  ([alloc](0004-spawn-image-staged-in-frames-alloc.md)); the loader no
  longer acts on a snapshot.
- After a kill, the run of the dead call stays claimed and charged to its
  class until the tick drain has zeroed it: about 10 s for 256 MiB on four
  CPUs ([teardown](0004-spawn-image-staged-in-frames-teardown.md)).

## CPU

- The masked stretches and the time the allocator lock is held, on a
  guest with 64 GiB, are in the table of the
  [alloc](0004-spawn-image-staged-in-frames-alloc.md) page; none grows
  with the length of the image or the size of RAM past its row.
- Trust checks: no hash of the image at all; the records are bounded as
  today.
- Loader: one shootdown serve per page
  ([`run.rs:59`](../src/elf/loader/core/load_segment/run.rs#L59 "serve_shootdowns")),
  no yield, as today. Each page is zeroed whole and then filled
  ([`frame_fill.rs:36`](../src/memory/asid_store/frame_fill.rs#L36 "write_bytes")).
  The span stays at most `IMAGE_PAGES_MAX` pages, so the pages handled
  without a yield do not change. The loader runs only for an image that
  passed the trust checks of its form.

## What a hostile or corrupt image can do under this decision

- A length of 0 or over the bound of its class: EINVAL, nothing reserved.
- A call refused by a check that needs no digest (the limits of the
  parent, the manifest, the slot, the names, the bound against the
  parent): the records copied, no frame claimed, no hash.
- An open caller, with any image up to 16 MiB, unsigned or corrupt: its
  pages for one copy and one hash, then EACCES; eight stages a second per
  group at most, then EAGAIN. All open callers together hold at most
  `OPEN_SHARE`, and nothing an open caller does reaches another share.
- A spawn-class caller, with images up to 16 MiB: up to `STAGE_GROUP` per
  group and `SPAWN_SHARE` with the groups it starts, then ENOMEM for
  itself and other spawn-class callers. The broker share and the open
  share, and the broker and open entries, stay whole, so the installer and
  every open application still stage. This is the remaining reach of a
  ProcessSpawn holder: the share of its own class.
- The installer, with images up to 256 MiB: `BROKER_SHARE`, as the user
  asks it to install.
- A thread killed in any yield of the call: everything the call took
  comes back through finalize and the tick drain; nothing is lost.
- A source unmapped or rewritten during the copy: EFAULT, or the kernel
  keeps what it read; the digest and the loader see only the run.
- Frames free but in no single run: ENOMEM after a bounded search; the
  caller may try again.

## Left open

- Whether the spawn class may later take images up to 256 MiB from a
  share of its own. That is a later record, after the tests of conditions
  1 to 4 of the [review](0004-spawn-image-staged-in-frames-review.md) have
  passed on a booted SMP guest. Until then a native toolchain over 16 MiB
  starts through the installer.
- New unsafe code: one slice over the directmap of the run, live while the
  entry is owned, with the run never lent, mapped to a user or freed
  before the slice ends.
- Splitting a frame shortage of the loader from a malformed image, ENOMEM
  against ENOEXEC. Every such refusal is `ElfError::MemoryAllocationFailed`
  today ([`map_image.rs:67`](../src/elf/loader/core/map_image.rs#L67 "MemoryAllocationFailed"))
  and every load error becomes `SpawnError::ElfLoad`
  ([`load_elf_into_pid.rs:37`](../src/kernel_core/process_spawn/capsule_spawn/runner/install/load_elf_into_pid.rs#L37 "ElfLoad")):
  a later record.
- A yield every `PIECE` of file bytes in the loader, and a run of single
  frames where no contiguous run is free: each changes files
  `elf_loader_proofs` mounts, so each is a later record.
- Handing staged frames of whole read-only pages to the child instead of
  copying them.
