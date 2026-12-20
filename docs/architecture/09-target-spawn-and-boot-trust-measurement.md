# Spawn and boot trust: measuring and the trusted set

What measuring costs, how a measurement binds to the running code, and how the trusted set starts and grows.

## The cost of measuring

The digest is built from per-page digests so that the kernel can measure once and reuse:

- **Sealed pages are hashed once.** When a MemoryObject is sealed (`mem_seal`), the kernel computes and stores the digest of each of its pages; a sealed object can never be written again, so the digests stay true for its lifetime. Read-only segments are mapped straight from the sealed image object, so at `process_start` the kernel looks up their page digests and hashes nothing. A role of the Linux personality started a second time from the same sealed image costs only the writable pages.
- **Copied pages are hashed at start.** Writable segments are copies in fresh frames; the kernel hashes those pages at `process_start`. For a capsule they are its data and GOT, a small part of the image.
- **The final hash** is over 41 bytes per page of the span.

The hash itself is slow in ring 0 today. The kernel target disables SSE and AVX and builds with soft floating point (`x86_64-nonos.json:21`), so BLAKE3 runs without SIMD. Measured on one development host, the kernel BLAKE3 runs at about 190 to 218 MB/s against about 2.6 to 2.9 GB/s for the same crate in a capsule, and the spawn gate re-hashes the 9 to 12 MB personality image on every role spawn because only the STARK result is cached (`src/security/capsule_attest/path.rs:46-60`). The throughput figures come from that one host and were not re-measured for this document.

Three ways to pay less were weighed:

| Option | Measurement stays the kernel | Ring-0 cost |
|---|---|---|
| Hash once per sealed object and reuse, as above | Yes: the kernel computes every digest it records | About 150 lines (a digest array per sealed object) |
| A bounded SIMD region: save the FPU state, run BLAKE3 SSE4.1 or AVX2 path compiled for that one function, restore | Yes | About 200 lines, plus the review burden of the only vector code in ring 0 and the FPU save on that path |
| The verifier hashes and the kernel checks only a commitment | No: the record would be the verifier claim, and a compromised verifier could make it describe other bytes | Least |

The first is the design: it removes repeated hashing, which is most of the cost of the today, and keeps the measurement trustworthy. The second can be added if first-start hashing of large images still matters after measurement. The third is rejected, because the measurement record is the one fact the kernel guarantees independently of every userland component ([05-trusted-computing-base.md](05-trusted-computing-base.md)).

BLAKE3 stays in ring 0 for this (the external `blake3` crate the kernel already uses).

## How a measurement binds to what runs

| Link | Who establishes it | How it is checked |
|---|---|---|
| Trailer proves a statement over `D_file` and the required capabilities | The attestation pipeline at build time | The verifier, with the code of the today |
| `D_load` is the load digest of the same bytes as `D_file` | The verifier computes both from one sealed MemoryObject | The verifier is pinned by digest; the build publishes `D_load` beside `D_file`, so a remote verifier can recompute it |
| The address space holds exactly `D_load` in its executable span | The loader maps it | The kernel, at `process_start` |
| The running process is the one measured | The kernel records the measurement it computed | The attest service reports the table; a TPM quote covers it through PCR 14 |

A compromised loader cannot make a different image run: the start is refused. A compromised verifier can approve an image that should be refused, but cannot hide it: the measurement table records the true `D_load`, and the image cannot receive a class outside the ceiling.

## Bootstrapping the trusted set

The verifier cannot verify itself, and init must exist before anything can be spawned.

- **init** is a flat image inside the signed kernel image: a fixed header (magic, entry offset, up to four segments with offset, size, memory size, address and permissions) produced and checked by the build. The kernel maps it without an ELF parser and records its digest. Its bytes are covered by the bootloader signature over the kernel image ([`nonos-bootloader/src/kernel_verify/verify.rs:32`](../../nonos-bootloader/src/kernel_verify/verify.rs#L32 "verify_kernel_crypto")), so the kernel is not parsing untrusted input.
- **The pinned set** is a table in the kernel image of `(D_load, class_set)` for the components that cannot be verified by the verifier: the verifier itself, and optionally devmgr and names. `process_create` accepts, in place of a verdict, a request naming a pinned entry; `process_start` then requires `D_load` to equal the pinned digest. `VerdictAuthority` is granted only to the process started from the verifier pinned entry.
- **The boot package** replaces the 422 `baked_trust!` and 147 `include_bytes!` sites: one section of the kernel image holding the ELF, certificate, manifest and trailer of every boot capsule, plus the spawn plan of init as data. The kernel hands init a sealed, read-only MemoryObject over it and never parses it. Because the section is inside the signed kernel image, its integrity is the integrity of the kernel.

## Store-loaded capsules

Today `MkCapsuleLoad` copies the four artefacts from the installer and runs the same ring-0 path ([`src/kernel_core/process_spawn/capsule_spawn/mod.rs:23-45`](../../src/kernel_core/process_spawn/capsule_spawn/mod.rs#L23-L45 "from_vfs")). In the target the installer reads them from vfs, seals the image into a MemoryObject, asks the verifier for a verdict, and asks init (which holds `SpawnBroker`) to spawn on behalf of the requester. The rule the `from_vfs` path of today enforces, that the capabilities of a store-loaded capsule lie within those of the requester unless the requester is a launcher (`src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/bound.rs`), becomes the class-mask intersection with the creator, enforced by the kernel.

## Linux guests

Unchanged in shape. The personality already parses and maps guest ELFs in userland (`userland/capsule_linux/src/linux/image/load.rs`, `userland/capsule_linux/src/linux/image/segment.rs`) and verifies guest programs through the kernel verification calls (`userland/capsule_linux/src/linux/attest_publisher.rs`, `userland/capsule_linux/src/linux/attest_local.rs`). In the target those calls go to the verifier; guests keep class mask 0 (`src/process/foreign/spawn_guest.rs:42`).
