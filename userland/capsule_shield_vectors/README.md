# capsule_shield_vectors

Test 5 of the shield on the machine: the four pinned production wallet vectors proved by the same `nox_prover` that `nonos.shield` links, built as `nonos.shield` is built (the std layer, its heap, a rayon worker per online core), each proof and its format 7 form held to the pinned bytes [`userland/capsule_shield_vectors/src/main.rs:17-22`](src/main.rs#L17-L22 "//! Test 5, on the machine"). Development images only.

```text
boot (dev image, nonos-capsule-shield-vectors on)
    |
    v
shield_vectors -- nox_prover, vectors/ (transfer and withdraw, ETH and NOX)
    |
    `-- SHIELD-VECTORS lines on the serial console, then exit
```

## What it runs

| Piece | What it does | Source |
|---|---|---|
| Prover | `nox_prover` from the STARKs repository with `not_before` and `parallel`, the crate `nonos.shield` links through `shield_core` | [`userland/capsule_shield_vectors/Cargo.toml:15-16`](Cargo.toml#L15-L16 "The prover nonos.shield links") |
| BLAKE3 | pinned to 1.8.7, portable Rust only, so the capsule bytes do not depend on the assembler of the build host | [`userland/capsule_shield_vectors/Cargo.toml:22`](Cargo.toml#L22 "blake3 = ") |
| Vectors | `transfer-eth`, `withdraw-eth`, `transfer-nox`, `withdraw-nox`, each `request.json`, `seed.json`, `entropy.hex`, `proof.json` and `proof-format7.bin` embedded at build time | [`userland/capsule_shield_vectors/src/vectors.rs:33-50`](src/vectors.rs#L33-L50 "macro_rules! vector") |
| Thread pool | one rayon worker per online core with an 8 MiB stack, since a NONOS thread stack is a heap allocation with no guard page; one worker when that many cannot be had | [`userland/capsule_shield_vectors/src/pool.rs:17-25`](src/pool.rs#L17-L25 "//! The threads the prover proves on"), [`userland/capsule_shield_vectors/src/pool.rs:31`](src/pool.rs#L31 "const STACK") |
| Heap count | every allocation passes through a counting global allocator, so the peak is known | [`userland/capsule_shield_vectors/src/heap.rs:17-18`](src/heap.rs#L17-L18 "//! The heap the prover uses") |
| Machine | cores online and free memory from the `MkProcStat` header, the least free memory watched from a thread during each proof | [`userland/capsule_shield_vectors/src/machine.rs:17-19`](src/machine.rs#L17-L19 "//! What the kernel says about the machine") |
| Periodic cache | `build.rs` embeds the file `NONOS_PERIODIC_CACHE` names, or nothing [`userland/capsule_shield_vectors/build.rs:17-20`](build.rs#L17-L20 "//! The periodic cache nonos.shield ships"); the flake sets it for this capsule [`tools/nix/capsules.nix:247`](../../tools/nix/capsules.nix#L247 "NONOS_PERIODIC_CACHE=") | |

## Source of the vectors

The vectors are `spec/wallet-vectors-not-before` of the STARKs repository at the commit the flake pins, copied under `vectors/`; the production pool verifier accepts these four proofs [`userland/capsule_shield_vectors/src/vectors.rs:17-20`](src/vectors.rs#L17-L20 "//! The four pinned production wallet vectors"). The `shield-vectors-pin` flake check compares every file of the four with that spec byte for byte [`tools/nix/checks.nix:544-547`](../../tools/nix/checks.nix#L544-L547 "shield-vectors-pin = "). The seeds and entropy are public test inputs pinned in the STARKs spec, not keys of any wallet; an entropy file of the wrong length is refused [`userland/capsule_shield_vectors/src/vectors.rs:54-62`](src/vectors.rs#L54-L62 "pub fn entropy").

## What it checks, and what it prints

Each check is one serial line, `SHIELD-VECTORS PASS <what>` or `SHIELD-VECTORS FAIL <what>` [`userland/capsule_shield_vectors/src/serial.rs:21-25`](src/serial.rs#L21-L25 "pub(crate) const TAG"). In order:

1. `SHIELD-VECTORS start:` with cores online, prover workers, memory and free memory in MiB [`userland/capsule_shield_vectors/src/main.rs:45`](src/main.rs#L45 "start: {} cores online"). With no worker the run fails and ends `DONE 0 of 4 vectors` [`userland/capsule_shield_vectors/src/main.rs:51-53`](src/main.rs#L51-L53 "if pool::workers() == 0").
2. A shipped cache loads, and the same file with one bit of its root changed is refused [`userland/capsule_shield_vectors/src/cache.rs:27-39`](src/cache.rs#L27-L39 "pub(crate) fn shipped_cache"); without one the line says the first proof builds it.
3. Each vector: proved, then a line `proved from nothing` or `proved from the periodic cache` with the time in ms, the heap peak and the free memory of the machine before and at its least, in MiB [`userland/capsule_shield_vectors/src/prove.rs:57`](src/prove.rs#L57 "proved {from} in {ms} ms"). The first vector proves from nothing, as a wallet with no cache would, and the tree it builds must be the shipped cache byte for byte [`userland/capsule_shield_vectors/src/cache.rs:49`](src/cache.rs#L49 "the tree built here is the shipped cache"); the other three prove from the shipped cache, or from the tree the first built when the build ships none [`userland/capsule_shield_vectors/src/main.rs:62`](src/main.rs#L62 "if i == 1 && !SHIPPED.is_empty()").
4. For each proof: `proof.json` is the pinned one, its format 7 form is the pinned `proof-format7.bin`, and the format 7 form verifies [`userland/capsule_shield_vectors/src/pinned.rs:17`](src/pinned.rs#L17 "//! A proof held to the pinned bytes"), [`userland/capsule_shield_vectors/src/pinned.rs:33`](src/pinned.rs#L33 "the format 7 form verifies").
5. `SHIELD-VECTORS DONE <n> of 4 vectors byte for byte`, with `, shipped cache FAILED` appended when the cache check failed [`userland/capsule_shield_vectors/src/main.rs:68-70`](src/main.rs#L68-L70 "DONE {passed} of").

A run passes when every line is PASS and the last reads `DONE 4 of 4 vectors byte for byte`.

## Microkernel contract

| Right | Bit | Why | Source |
|---|---|---|---|
| CoreExec | `0x001` | run at all | [`userland/capsule_shield_vectors/Capsule.mk:9`](Capsule.mk#L9 "0x001  CoreExec") |
| IPC | `0x008` | the worker threads of the prover, through `MkThreadSpawn` | [`userland/capsule_shield_vectors/Capsule.mk:10`](Capsule.mk#L10 "0x008  IPC") |
| Memory | `0x010` | the heap of the prover, up to about 1.5 GB | [`userland/capsule_shield_vectors/Capsule.mk:11`](Capsule.mk#L11 "0x010  Memory") |
| Debug, optional | `0x100` | the result lines on the serial console | [`userland/capsule_shield_vectors/Capsule.mk:12`](Capsule.mk#L12 "0x100  Debug") |

Required `0x19`, optional `0x100` [`userland/capsule_shield_vectors/Capsule.mk:26-27`](Capsule.mk#L26-L27 "CAPSULE_REQUIRED_CAPS"). The manifest names `service:4988:shield_vectors`; it serves no requests [`userland/capsule_shield_vectors/Capsule.mk:23`](Capsule.mk#L23 "CAPSULE_SERVICE_ENDPOINT"). The kernel mirror is `src/userspace/capsule_shield_vectors` [`userland/capsule_shield_vectors/Capsule.mk:28`](Capsule.mk#L28 "CAPSULE_KERNEL_MIRROR").

## Who may run it

Only a development image. `tools/nix/config.nix` refuses the feature beside any loader but `dev-qemu` [`tools/nix/config.nix:330`](../../tools/nix/config.nix#L330 "nonos-capsule-shield-vectors"), and the kernel mirror refuses to compile beside `nonos-release` [`src/userspace/capsule_shield_vectors/mod.rs:23`](../../src/userspace/capsule_shield_vectors/mod.rs#L23 "compile_error!"). The capsule is `CAPSULE_DEV_ONLY`: no make lane signs or enrolls it, and only the development seal enrolls it [`userland/capsule_shield_vectors/Capsule.mk:29-31`](Capsule.mk#L29-L31 "A development test").

## Build and boot

1. Set `features = ["nonos-capsule-shield-vectors"]` in `nonos.toml`. Do not commit it.
2. `make dev-image`, then `make dev-boot QEMU_ARGS="--smp 4"`; `QEMU_ARGS` reaches the QEMU runner [`mk/top/dev.mk:16-17`](../../mk/top/dev.mk#L16-L17 "dev-boot:").
3. Read the serial log for the lines above.

`dev-image` and `dev-boot` are described in [make-targets-boot.md](../../docs/build/make-targets-boot.md). A booted run: Not tested in this release.

## On the host

`userland/shield_vectors_proofs` mounts these modules by `#[path]` and runs the same proofs on the host; see [its README](../shield_vectors_proofs/README.md). Its binary proves the four vectors in the `shield-vectors-prove` flake check [`tools/nix/checks.nix:571-577`](../../tools/nix/checks.nix#L571-L577 "shield-vectors-prove = "), and its tests run in `proofs-shield_vectors_proofs` with the shipped cache [`tools/nix/checks.nix:73`](../../tools/nix/checks.nix#L73 "needsPeriodic = "). No flake check boots this capsule.
