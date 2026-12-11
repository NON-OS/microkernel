# Refinement status

A Lean theorem proves a property of a Lean model. Whether that says anything
about the running kernel depends on how tightly the model is bound to the Rust.
This file states, honestly, the binding level of each module, so a reader can
tell a proof about the code from a proof about a model that the code is meant to
match.

There are three levels.

```
  level 1  extraction        the Rust is translated to Lean by Aeneas and the
                             model is proven to refine the extracted code
  level 2  differential      a proof crate includes the real Rust via #[path]
           and model check    and checks it against the model over the input
                             space (sampled by cargo test, exhaustive by Kani)
  level 3  specification      the model is machine-checked in Lean and states
                             the property the implementation must satisfy; the
                             mechanical tie to the Rust is not yet in place
```

A level 3 entry is not a claim about the code. It is a checked statement of the
contract the code owes. Moving an entry to level 2 or 1 is tracked work.

## Level 1: extraction (Aeneas)

| Module | Kernel code | Binding |
| --- | --- | --- |
| `Capability`, `CapabilityBits` | `src/capabilities` | `verification/extraction` translates the Rust with Charon and Aeneas into `NonosExtraction/Caps.lean`; `Refinement.lean` imports these two and proves the model refines it |

## Level 2: differential and Kani proof crate

| Module | Kernel code | Proof crate |
| --- | --- | --- |
| `Seqlock` | `src/sys/sync/seqlock` | `userland/sync_proofs` (differential tests and Kani over the sequence discipline in `pure.rs`) |
| `Buddy` | `src/memory/buddy_alloc` | `userland/mechanism_proofs` (differential tests and Kani over the order and buddy-address arithmetic in `constants/helpers.rs`) |
| `Bitmap` | `src/memory/phys/bitmap` | `userland/mechanism_proofs` (differential tests and Kani over the bit-index arithmetic in `index.rs`) |
| `Timer` | `src/process/scheduler/smp` | `userland/mechanism_proofs` (differential tests and Kani over the elapsed-tick test in `interval.rs`) |
| `Ring` | `src/kernel_core/surface_registry` | `userland/mechanism_proofs` (differential tests and Kani over the index wrap in `ring_math.rs`) |
| `Refcount` | `src/memory/page_info` | `userland/mechanism_proofs` (differential tests and Kani over the decrement in `refcount.rs`) |
| `Bounds` | `src/elf/loader/core/writable.rs` (`covers`) | `userland/mechanism_proofs` (differential tests and Kani over `covers`, the check `apply_relative_relocations` makes before every write) |
| `Rflags` | `src/arch/x86_64/context/rflags.rs` | `userland/mechanism_proofs` (differential tests and Kani over `sanitize` and `sanitize_user` for every 64-bit input; the Lean side pins the mask constant to the bit positions it stands for) |
| `SpawnCaps` | `src/security/capsule_manifest/verify/caps_bits.rs` | `userland/mechanism_proofs` (differential tests and Kani over the ceiling, grant and install arithmetic that `check_ceiling` and `check_grant` delegate to) |
| `Isolation`, `Paging` | `src/memory/paging` | `userland/kernel_proofs` (page permission W xor X, over all bit patterns) |
| `Loader` | `src/elf` loader | `userland/kernel_proofs` (segment bounds) |
| `Syscall` | `src/syscall` numbers | `userland/kernel_proofs` (decode totality and registry agreement) |

The proof crates run in CI: `.github/workflows/verify.yml` runs each crate
`cargo test` and clippy, and a Kani job runs the model checks for all inputs.

### Constants

A level 3 module states the kernel constants as its own Lean literals, so
the two agree only until someone edits one of them. `mechanism_proofs`
includes the real constant definitions by `#[path]` and holds them against the
numbers the specifications quote, in `constants_tests.rs`. Editing
`CANONICAL_LOW_MAX`, the page sizes, or `MAX_MESSAGE_SIZE` without editing the
Lean file that quotes it fails CI.

This covers the constants the specifications actually rest on. Bounds defined
privately inside a module that pulls in kernel dependencies, such as
`MAX_DEMAND_PAGES` and `MAX_TRACKED` in `demand_cap.rs`, cannot be included
this way and are still stated in Lean alone.

## Level 3: specification, binding pending

These modules are machine-checked in Lean with no `sorry`, and each names the
kernel subsystem it abstracts. The mechanical tie to that code is the backlog.

| Module | Kernel subsystem |
| --- | --- |
| `Secure`, `NonInterference` | the whole step machine: spawn, IPC, mapping and `dmaMap`, which is an abstract step here with no tie to `src/hardware/broker/dma` (NKA-2026-037) |
| `Authorization` | `src/syscall` cap table and token grants. Not extraction-bound: no refinement imports it, and its theorems restate its own definitions (`Grants`, the gate); `userland/kernel_proofs` checks `is_allowed` against the same properties as Rust tests (NKA-2026-036) |
| `Crypto` | the tag comparison under every MAC, AEAD and signature check. Its theorems restate `Accepts`; `userland/crypto_proofs` checks `ct_eq` (NKA-2026-036) |
| `ReplyAuthorization` | `src/syscall/microkernel/ipc/pending_reply` (the table operations as written, with the key each caller passes) |
| `UserWalk` | `src/usercopy/walk` (the model mirrors `walk` branch for branch and `access.rs` on top of it; the descriptor predicates it names are already code-bound through `verification/extraction`) |
| `Mutex` | `src/sys/sync/irq_mutex` |
| `Spinlock` | `spin::Mutex` wrappers in `src/sys/sync` |
| `PageTable` | `src/memory` address space and paging |
| `MemGrant`, `Heap`, `Zeroize` | `src/memory` grants and allocation |
| `Iommu` | device DMA windows under `src/hardware` |
| `Tlb` | TLB shootdown under `src/memory` |
| `CapTable`, `Dispatch` | capability tables and the syscall dispatch under `src/syscall` |
| `Scheduler` | `src/process/scheduler` (the claim transition in `selection/select.rs` is modelled, not code-bound: `ProcessState` lives in `process/core/types.rs`, which pulls in `VirtAddr`, `Context` and `Vec`, so it cannot be `#[path]`-included without duplicating the state type) |
| `Epoch` | RCU-style reclamation across the kernel |
| `Signal` | none: the kernel delivers no signals since signal-delivery steps 1 to 3 deleted it; `src/process/signal` holds only the numbers exit codes use |
| `Reaper` | the process table |
| `Rng` | entropy under `src/crypto` |
| `Endpoint` | IPC endpoints |
| `Fd`, `Vfs` | none: the kernel descriptor tables and VFS they modelled were deleted from `src/fs`, which now holds only the storage capsules' kernel side |
| `TokenBucket` | rate limiting in the network path |
| `Quota`, `Nonce` | none: the resource token they were bound to had no caller and was deleted |
| `Mmio` | the window check of the broker in `src/hardware/broker/mmio/window.rs`. It was bound to `validate_mmio_region` in `src/drivers/security`, which nothing called and which was deleted |
| `Priority` | run-queue selection in `src/process/scheduler/selection`. It was bound to `SchedAttr::effective_priority` in a policy registry nothing consulted, which was deleted |
| `Interval`, `Vma` | `Vma::overlaps` and `Vma::contains` in `src/process/address_space/types.rs`. They were bound to `src/memory/region/overlap.rs`, which no live code called and which was deleted; `types.rs` pulls in paging and the frame allocator, so the range test has to move to a file of its own before it can be `#[path]`-included |
| `Cow` | copy-on-write pages |

`Futex` already has a code-bound proof: the wait-queue discipline in
`src/syscall/microkernel/futex/queue.rs`, which `wait.rs` and `wake.rs` call, is
checked against `Nonos/Futex.lean` by `mechanism_proofs` (first in first out
order, exact wake count, no lost waiter). The futex module lives on a feature
branch not yet merged to main, so that binding lands at level 2 when the branch
does.

The attestation, anti-rollback and STARK modules bind to code through the
differential harnesses and published-vector checks described in the top-level
`ARCHITECTURE.md`.
