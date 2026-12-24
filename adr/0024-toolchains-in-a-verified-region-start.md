# ADR 0024, start: the release route that starts a program from a bundle

Part of [ADR 0024](0024-toolchains-in-a-verified-region.md).

**Status:** accepted with conditions after its security review, each met
on these pages and listed on the
[conditions](0024-toolchains-in-a-verified-region-start-conditions.md)
page; not built. A first review rejected the draft; later rounds accepted
the revisions with conditions. Not to be built before the booted SMP kill
tests of ADR 0004, its C0, have run and passed, but for S1 and S3 to S5 of the [units](0024-toolchains-in-a-verified-region-start-units.md#the-order) page. An amendment for unit T8 of the
[plan](0024-toolchains-in-a-verified-region-plan.md), the route the
[trust](0024-toolchains-in-a-verified-region-trust.md#at-start) page leaves
open and finding 6 of the first
[review](0024-toolchains-in-a-verified-region-review.md) asks for. A change
to trust paths: spawn, the stage books, the vfs gate, the trust set, a new
kernel call. Nothing here is built.

| Page | What it holds |
|---|---|
| this page | the context, the decision, what the route depends on, the open items, the owner |
| [route](0024-toolchains-in-a-verified-region-start-route.md) | the call, the checks in order with the errno of each refusal, where the bytes come from, what a killed caller leaves; the files of a person in and out of a root start on the [work](0024-toolchains-in-a-verified-region-start-work.md) page |
| [ends](0024-toolchains-in-a-verified-region-start-ends.md) | what a killed caller leaves, the hashes claim, how a run ends with its starter |
| [chain](0024-toolchains-in-a-verified-region-start-chain.md) | a program of the own bundle started by a run: depth, live count, charge, ceiling, errnos; the clients that start one and the files they read on the [clients](0024-toolchains-in-a-verified-region-start-clients.md) page |
| [table](0024-toolchains-in-a-verified-region-start-table.md) | the release table in the trust set, its ledger and build checks, the `TOOL_TREES` rows, the rooted gate |
| [bounds](0024-toolchains-in-a-verified-region-start-bounds.md) | the caps ceiling, the broker entry, the local form, the environment, what a hostile input can do; how a started program finds its bundle on the [paths](0024-toolchains-in-a-verified-region-start-paths.md) page |
| [units](0024-toolchains-in-a-verified-region-start-units.md) | the units in order, the review class and gate of each |
| [tests](0024-toolchains-in-a-verified-region-start-tests.md) | each test and the planted revert it catches |
| [conditions](0024-toolchains-in-a-verified-region-start-conditions.md) | each condition of the review of the draft and where it is met |

## Context

A program of a bundle is signed as a capsule by the seal (T7). Its
certificate, manifest and trailer sit in the store; its ELF sits in the
bundle, read only through the chunk check. No call starts it. The calls
that start a signed program take the image from user memory, held to
16 MiB on the heap
([`bounds.rs:27`](../src/syscall/microkernel/capsule_load/bounds.rs#L27 "ELF_MAX")),
or stage it in frames for the installer alone, behind `nonos-staged-load`
([`handle.rs:51`](../src/syscall/microkernel/capsule_load/handle.rs#L51 "nonos-staged-load")).
`MkToolRun` starts a baked tool by name and writes its start header itself
([`tool_run.rs:48`](../src/syscall/microkernel/tool_run.rs#L48 "sys_tool_run")),
but only from an image built into the kernel.

## Decision

1. **One call, by name.** `MkToolchainStart(req)` starts the program a row
   of the release table names. The Terminal makes a root start, for what
   the person types; a run makes a chain start, of a program of its own
   bundle alone.
2. **Bytes from the bundle, by the kernel.** The kernel reads the image
   itself through the chunk check, never from user memory, into a run of
   the stage books of ADR 0004, and hashes it there. Every buffer of the
   route that lives across a yield is in the entry of the call; the block
   transport leaves a bounded residue on a kill.
3. **Signed files from the caller, pinned.** The caller hands the
   certificate, manifest and trailer of the store. The row binds the
   BLAKE3 of the manifest; the manifest binds the hash of the image. The
   verified spawn checks all three as for any capsule.
4. **A ceiling in the kernel.** A bundle program holds at most CoreExec,
   IPC, Memory, FileSystem and Crypto, checked with no launcher waiver.
5. **The header by the kernel.** Arguments and environment come as two
   blobs; the kernel checks them and writes the header. No deputy relays.
6. **One own toolchain.** A run reads `/toolchains/<own>`, and may stat
   `/toolchains`; nothing else outside its root.
7. **One broker entry.** Every start of this route together holds at most
   one entry of the broker class, so three stay for the installer.

## What the route depends on

| Unit | What it gives the route | On main |
|---|---|---|
| T4 | `MkToolchainList`, `MkToolchainRead`, the chunk check, the cache | built |
| T5 | vfs serving `/toolchains`, and the list read at the start of vfs | built: read only, every byte through the chunk check (`userland/capsule_vfs/src/bundles/`) |
| T6 | the region on an installed disk | built: the installers copy it and an update rewrites or clears it (T6a to T6d, host tests; booted install not run); the route works on a live stick without it |
| T7 | the programs of a bundle signed as capsules, the table written | not built |
| ADR 0004 | C0 run and passed, then `nonos-staged-load` on for every build | the books are built behind the feature; the booted tests are not run |
| ADR 0006 | the tool trees, the tool mark, the run root, the release strip | built; the tool form and named form are for a development kernel alone |

## Open items, for later records

- **What a person builds, on a release.** The program `cargo build` or
  `cc` writes, and a build script or proc macro host cargo starts, are
  local builds. A release refuses the local form, and this amendment does
  not design a sound release consent for it
  ([bounds](0024-toolchains-in-a-verified-region-start-bounds.md#the-local-form)).
  Done of the plan needs that later record.
- **Fetched crates.** The ceiling holds no Network, so `cargo` builds from
  sources vendored in the bundle or laid in its run.
- **A block read with no heap.** Each block transport allocates before it
  yields, so a kill leaves at most `READ_HELD_MAX` of heap
  ([ends](0024-toolchains-in-a-verified-region-start-ends.md)); a read into
  buffers the caller owns, in every backend, is a later record.
- **A program in a part.** A chain starts a program whose row names the
  bundle of the chain; a program that lives only in a part does not start.

## The owner

The release seal, the release keys, the roots, `VERSION`, the choice of
which programs a release table names, and the slots of the capsule root
they take (finding 7) belong to the owner. Nothing in this design needs a
release key or a change of `VERSION`. A development seal with its
throwaway keys writes a development table, and every test here runs on a
development image first.
