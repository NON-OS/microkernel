# The build budget

How long NØNOS takes to build, and how much memory and disk, on a laptop:
8 cores, 8 GiB and 30 GB of disk. NØNOS builds on such a machine and needs
no larger one. The limits (`tools/nonos_build_budget/budget.json`):

| Phase | Wall time | Peak memory | Disk |
|---|---:|---:|---:|
| clean, the development image with its proofs | 10 min | 8 GiB | 30 GB |
| warm | 1 min | 8 GiB | 30 GB |
| incremental, after a one-file change | 2 min | 8 GiB | 30 GB |

Every `tools/nonos-dev-image` run ends with the same three figures for
itself, so any build shows where it stands:

```
[BUDGET] wall=412.3s peak=5.81GiB disk=12.40GB
```

Peak memory sums every process of the tree of the build and every nix build
user process, so builds a nix daemon runs count too; disk is how far the
filesystems holding the checkout and the nix store grew
(`tools/nonos_build_budget/tree.py`, `line.py`).

## Measure it

```
tools/build-budget.py run --out record.json --set store=$HOME/budget-store --set checkout=.
tools/build-budget.py check record.json
tools/build-budget.py table before.json after.json
```

`run` builds the development image three times, as
`tools/nonos_build_budget/budget.json` says:

| Phase | What it builds |
|---|---|
| clean | the image into an empty nix store of its own |
| warm | the same again, every input already in that store |
| incremental | the same after a one-line change to one capsule source, put back afterwards |

Each build runs on 8 CPUs only (`--cores`), and is stopped once its
processes together hold more than 8 GiB (`--mem-gib`), as the laptop would
run out. The record keeps the wall time of each phase, the peak memory of all its
processes together, its disk growth, and how it ended. The nightly CI run
measures all three phases (`.github/workflows/ci-build-budget.yml`) and
keeps the record as an artifact. `check` exits 1 when a phase
passes its limit in `budget.json`, failed, or was not measured.

The store must be a directory no other user can write to, not under
`/tmp`; nix refuses a store below a world-writable directory. A new
directory is a clean store, so the store of the host itself is never collected.

On a host without Actions, run it from a fresh clone, since the incremental
phase touches the checkout, and give each night a new store directory so the
clean phase starts empty. An old store files are read-only:
`chmod -R u+w` before `rm -r` frees it, about 30 GB per night kept.

## Where the time goes

Every capsule is a nix derivation of its own (`tools/nix/capsules.nix`),
182 of them, and each one compiles `core` and `alloc` (and `std`, for ten)
with `-Zbuild-std`, sharing nothing with the others. For `capsule_vfs` on 4
CPUs, the clean build takes 22.1 s, and 22.8 of its 36.2 CPU-seconds are
the standard library (core alone 15 s). Built against a sysroot made once
from those same libraries, the capsule takes 4.6 s. Its bytes are then the
same on every build of that sysroot, but not the bytes of the
`-Zbuild-std` build: one more 24-byte entry in `.data.rel.ro`.

121 capsules build with one release profile (core and alloc, opt-level 2,
no LTO, 16 codegen units, panic abort).

## One standard library per profile

The standard library a capsule `-Zbuild-std` compiles depends only on its
release profile, the build-std crates and features, the toolchain and the
flags std is built with. A crate with nothing in it and the same profile gets
the same `core`, `alloc` and `compiler_builtins`, byte for byte. So
`tools/nix/capsules.nix` can build each such combination once, as a sysroot
(12 for the 148 capsules compiled from source), and have each capsule link
against its own with `--sysroot` instead of compiling the library again.

That is off (`sharedStd`) until the receipts are regenerated with it. On, a
capsule no longer lists `core` as a dependency of its own crates, so their
identity, and the bytes of the capsule, differ from those of the `-Zbuild-std` build;
they are the same on every build of a commit. Every capsule hash then
changes once, in the same series as the receipts, and the next seal signs
the new hashes.
