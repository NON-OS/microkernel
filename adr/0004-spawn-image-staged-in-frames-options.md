# ADR 0004: the options weighed for a larger spawn image

Part of [ADR 0004](0004-spawn-image-staged-in-frames.md), status proposed,
revised after the second security review, for a third review.

## Options weighed

**A larger fixed bound.** At 32 MiB the Go compiler fits. `CALL_MAX`
becomes 33 955 840 bytes and two calls 67 911 680: over two thirds of the
96 MiB heap of the smallest machine, where the heap floor then admits one
spawn at the bound at a time. The next toolchain moves it again, and a
heap copy can never reach the span the loader already allows (256 MiB):
one allocation is at most
[`MAX_ALLOCATION_SIZE`](../src/memory/heap/constants.rs#L51 "MAX_ALLOCATION_SIZE"),
256 MiB, of a heap of at most 320 MiB. Rejected.

**A bound per capsule in its signed manifest.** The manifest carries no
length ([`manifest.rs:41`](../src/security/capsule_manifest/schema/manifest.rs#L41 "payload_hash")
is the only field about the image), so this is a new schema version. The
local, release and copy forms carry no manifest at all, and a toolchain
built on the machine starts through the local form. A hostile caller can
pair any signed manifest in the store with its own image, so the declared
length bounds nothing it cannot choose. The cost per byte stays the same.
Rejected.

**Streaming measurement, with no whole copy.** Measuring user memory and
then mapping user memory lets the caller, another thread of it or a process
sharing the pages rewrite the bytes between the two: the child runs bytes
that were never measured. Measuring as each page is copied into the child
needs the process to exist before the check, the reverse of the order
above, and the loader reads headers, the dynamic table and relocations
from anywhere in the file. Rejected for the image as a whole; the one part
kept is that the digest is taken in the same pass as the copy.

**Mapping file-backed segments from the store.** The store is a userland
service (`userland/capsule_vfs`) whose pages it owns and may write, and the
kernel has no page cache of its own. Mapping those pages into a child would
let a service change verified text after the check. The kernel needs a
copy it owns and nobody else writes, which is what the decision builds.
Rejected.

**The image staged in frames.** Chosen. The security review checked that
measuring the run and not user memory closes the window between measure
and map, since the run is reached only through the directmap of the
kernel, and that every consumer reads the one digest. Its defects were in
the release of the run, the reserve, the masked time, the shares, the
pairing of digest and bytes and the order of the checks; the revised
design answers each, see the [review](0004-spawn-image-staged-in-frames-review.md).
