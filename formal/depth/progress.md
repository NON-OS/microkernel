# Milestones and the scoreboard

Part of [DEPTH.md](../DEPTH.md).

## 3. Milestone 1a: delivered

`formal/Formal/Cap/` holds 6 files, 1,462 lines and 80 theorems. It builds with Lean 4.15.0 and core only; there is no mathlib.

Commands run, all clean:

```
lake build                            Build completed successfully
scripts/check_axioms.sh               check_axioms: ok   (39 headline lines, was 24)
python3 -I scripts/gen_tables.py --check   exit 0
```

Every new headline theorem rests on `[propext, Quot.sound]` or fewer; `revocation_complete` rests on no axiom.

| Theorem | Statement |
|---|---|
| `inv_reachable` | The invariant holds in every reachable state. It covers: masks within the ceiling; held classes in the mask; every capability traces to a created object; derivation links are live, same-object, rights-shrinking and older; handles are valid; process names are live. |
| `capability_integrity` | Every capability is to a kernel-created object with no extra right, and its parent slot holds the same object with at least its rights. |
| `derived_within_ancestor`, `derivation_acyclic` | Rights shrink along every derivation chain, and the derivation relation is a forest. |
| `ceiling_respected` | `class_mask ⊆ CEILING`, and the class of no held capability is outside the mask or the ceiling. |
| `class_mask_fixed`, `new_mask_bounded` | Masks never grow, and the mask of a child is within its creator mask and the ceiling. |
| `revocation_complete`, `revoke_keeps_source` | After `cap_revoke(a)`, nothing is derived from `a`, and `a` itself remains. |
| `delete_keeps_derivation` | Deleting an intermediate slot hides no descendant from the revoke of an ancestor. |
| `authority_from_authority` | No step creates authority to an existing object. |
| `fresh_process_named_once`, `exit_unnames` | There is no pid-reuse authority. |
| `revokeExec_spec`, `revoke_enabled` | A computable revoke meets the relational spec, and the bound on its walk (the clock) is its termination proof. |

What it is not: it is not bound to code. The object-capability table does not exist in Rust until phase 3. It is the specification that the refinement targets of M2.

Design decisions the spec forced on 07/08:

- **G1.** `cap_delete` re-links the children of the deleted slot to its parent.
- **G2.** `cap_move` re-points the children of the moved slot.
- **G3.** `cap_copy` into another process needs a Grant right that the Process kind lacks of 07. The design of the kernel drops cross-process `cap_copy`, so capabilities cross only by IPC transfer over an endpoint with Grant, as in seL4. Dropping it makes `MayWrite` the table of the caller and shrinks the spec.
- **G4.** Process exit requires an empty table.

The kernel takes G1, G2 and G4, with one addition: teardown is preemptible between slots. It designs phase 3 around one pure `step(&mut CapState, Call)` module over fixed arrays, with no lock, atomic, allocation or closure inside.

### Findings about the code of the today (for the interim, until phase 5)

- `MkCapGrant` and `MkCapRevoke` are live. They are in the registry (`abi/registry/mk2.rs:29`) and are routed through `microkernel_ops/ops2.rs:33` to `sys_cap_grant` and `sys_cap_revoke`.
- The handler calls `grant_rule::grant_decision`. `extraction/sweep/capability_grant_rule` does not export it; it exports only the four helpers. So the decision that actually runs on the grant path has no extracted proof. Fix: one entry in the sweep crate plus a refinement lemma, as a separate commit.
- `process::caps::reissue` on `Change::Grant` publishes to group members one by one. If minting fails partway, some threads hold the grant and others do not. Minting is deterministic in practice (the key is present or absent for the whole loop), so this is not a hazard today. It is an unstated assumption, and it belongs in `ASSUMPTIONS.md` or in a pre-check before the loop.

## 4. The scoreboard

`formal/scripts/scoreboard.py` generates `formal/SCOREBOARD.md` and `formal/scoreboard.json` from the built image. Nothing in them is written by hand.

The run below is x86_64, the default `microkernel-core` feature set, and the release profile (`opt-level 3`, fat LTO), built with the verification stack merged on top. The merges of Main since the last run deleted loader code and added spawn, TPM and NUMA calls, so the denominator moved: 7,726 functions before, 7,858 now.

| Measure | Value |
|---|---:|
| Function symbols in the ELF | 2,119 |
| NØNOS functions with code in the image, inlined included | 7,858 |
| Refined to a whole-kernel spec | 0 |
| Extracted, tied by a theorem to the formal/ model | 6 (0.1%) |
| Extracted with a property theorem | 410 (5.2%) |
| Extracted, no property theorem yet | 521 (6.6%) |
| Not extracted; file included by a test or Kani crate | 1,315 (16.7%) |
| No evidence | 5,606 (71.3%) |
| Extracted functions in compiled files | 2,581 |
| … of which have any code in the image | 937 |
| `unsafe` blocks / `unsafe fn` / `unsafe impl` | 1,087 / 324 / 17 |
| `asm!` / `global_asm!` / `naked_asm!`, plus `.S` files | 245 / 2 / 16, plus 12 |
| unsafe and asm sites marked proved or modelled | 0 of 1,691 |
| Registered assumptions | 154 |
| … of which Lean axioms outside the standard three | 74 |
| the seven open assumptions of seL4 closed by NØNOS | 0 |

How each measure is taken:

- **Inlined functions.** These are counted from the DWARF of the post-LTO object of the rustc. A function counts only if it is inlined into a function whose symbol survives the link. `linker.ld` discards `.debug*`, so the linked image has no DWARF. The debug build `.text`, `.rodata` and `.data` are the same size as those of the release image.
- **The "tested" tier is file-level.** It means the file of the function is `#[path]`-included by a `*_proofs` crate, not that a test exercises that function.
- **Extracted functions with no code in the image.** The largest single fact here: 1,644 of the 2,581 extracted functions in compiled files have no instruction DWARF can attribute to them in this image. Either nothing reachable in this feature set calls them, or every call was folded into a constant. The other profiles need the same run before any of these is called dead.

Reproduce:

```sh
NONOS_SIGNING_KEY=<any 32-byte seed> cargo build --release --target x86_64-nonos.json \
  -Zbuild-std=core,alloc -Zbuild-std-features=compiler-builtins-mem
CARGO_TARGET_DIR=<dir> CARGO_PROFILE_RELEASE_DEBUG=1 CARGO_PROFILE_RELEASE_STRIP=none \
  NONOS_SIGNING_KEY=<seed> cargo rustc --release --bin nonos-kernel --target x86_64-nonos.json \
  -Zbuild-std=core,alloc -Zbuild-std-features=compiler-builtins-mem -- -C save-temps
python3 -I formal/scripts/scoreboard.py --elf target/x86_64-nonos/release/nonos-kernel \
  --deps target/x86_64-nonos/release/nonos-kernel.d \
  --dwarf-obj <dir>/x86_64-nonos/release/deps/nonos_kernel-*-cgu.0.rcgu.o \
  --dwarf-image <dir>/x86_64-nonos/release/deps/nonos_kernel-<hash> --commit <sha>
```

## 5. Progress since the first report

### Specification

`formal/Formal/Cap` now covers M1a, M1b and M1c: 128 theorems in 2,860 lines. The full `formal/` build and the axiom gate pass (51 lines), and the only axioms are `propext` and `Quot.sound`. The axiom gate is `check_axioms.sh`.

- **Capabilities.** Cross-process `cap_copy` is dropped; capabilities move between processes only by IPC transfer over an endpoint with Grant. `cap_move` is confined to the table of the caller.
- **IPC.**
  - `delivery_authorized`: every message is the reply to the call of the receiver, or carries the badge of a Send capability its sender held, to an endpoint the receiver held with Receive.
  - `badge_origin`: badges appear only by minting.
  - `reply_only_to_caller` and `reply_once`: reply rights are one-shot.
  - `notification_authorized`: only Signal holders set notification bits.
  - Blocked threads hold the capability they blocked through, and revoke cancels them.
- **Memory.**
  - `map_authorized`: a page is mapped only by a holder of Map on both the address space and the memory object, and of MapWrite for a writable mapping.
  - `no_frame_aliasing`: two mappings of one frame are mappings of one object.
  - `sealed_not_writable`, `sealed_stays`: sealing is effective and permanent.
- **Scheduling (M1d).** A thread object has a level; `thread_set_priority`
  sets it through a Thread capability with the Priority right, and a process
  maximum is fixed at creation to that of its creator.
  - `sched_priority_bound`: a step that changes the level of a thread is taken by a
    running holder of that thread with Priority, and the level is at most that
    the maximum of holder.
  - `max_inherited`, `level_bounded`: maxima are inherited, never raised, so no
    level exceeds those of init.
  - `pick_highest`: the pick of the scheduler is ready and nothing ready is more
    urgent.
  - `Inv`, `IpcInv`, `MemInv` and the new `SchedInv` hold after every step,
    the new one included.

- **Object quota (F5).** `St.made` counts the endpoints of each process and
  notifications; `create` of one needs the count below the limit of the
  the mask of the creator. `made_bounded`: no process exceeds the largest limit
  (1,024). The target as first written, the limit of the current mask, does
  not hold: a mask change can remove RegisterService from a process holding
  1,024 objects. It then makes no more, because the kernel checks the limit
  at each make, and that check is `create` premise.

### Proofs bound to running code

The two tools are:

- `tools/extraction/module_crate.py` extracts every function of a kernel file, whatever its signature.
- `tools/extraction/never_fails.py` proves, function by function, that the extracted code returns normally on every input: no overflow, out-of-bounds index, division by zero or panic, any of which halts this kernel.

Each theorem is checked by Lean. A proof that rests on `sorry`, or on any axiom beyond the standard three, is dropped rather than counted. Of these proofs, 462 modules are listed in `verification/extraction/modules.json`, and CI rebuilds each one and fails on drift. The result at the tip of this branch, measured on the shipped x86_64 image built from it. Counting rules:

- A function counts as proved only when a theorem *statement* names it, directly, through an `open … renaming` alias, or through a crate-root wrapper whose whole body calls it.
- An earlier rule matched names anywhere in a proof file, including tactic text and doc comments, and over-counted. The 311 reported before that rule was tightened is superseded by these figures. The "start of work" column was measured under the old rule, so it overstates the starting point.
- A function whose translated body is `sorry` is not counted as extracted.
- Private functions count. Aeneas documents a private function on one line, `Source: … -/`, with no `Visibility:` line, and an earlier pattern skipped every such function, both in the prover and in the scoreboard.
- Proofs of code with no instructions in the shipped image are listed, not counted: 863 functions (`proved_not_in_image` in `scoreboard.json`).
  - 302 are derived methods or closures (`clone`, `eq` and the like) the compiler erases.
  - 56 are in aarch64 or riscv64 files.
  - 505 are ordinary functions nothing in this image calls.
    - 87 have no caller anywhere in the kernel `src/`, in any build: their name appears only where it is defined. These are dead code, to be removed together with their proofs. The scoreboard flags them as `no_caller_in_src`.
    - The others are named somewhere else in `src/`. Each may be called in another build, or may share its name with a different function; deciding which needs a check by type, not by text.

| | Start of work | Now |
|---|---:|---:|
| Running kernel functions with a property theorem | 132 | 410 |
| Extracted kernel functions with code in the image | 253 | 937 |
| Distinct running kernel functions proved never to fail |, | 339 |

The last row counts the property-tier functions of the image that a `_never_fails` the statement names of theorem. Counted the same way, the previous image had 336; its reported 337 came from an earlier count.

### The capability core moved to Vec tables (M2)

The core now keeps the table of each process in a `Vec` with a derivation index beside it, and revoke walks that index. The three files that tied the fixed-array core to `Formal.Cap.Step` no longer type-check against the new extraction and are removed. Each of their theorems is open: to be re-proved against the Vec core in M2. Until then the scoreboard counts tied as 0 (28 to restore in M2).

- `CapCoreRefinesRefinement.lean`: `absSlot_inj`, `maskOf_of_head`, `admits_has`, `get_spec`, `checked_add_some`, `absCap_rp`, `abs_lookup`, `delete_refines`, `move_refines`, `within_of_and_not`, `and_not_of_within`, `ne_zero_iff`, `ne_zero64_iff`, `derive_refines`, `copy_refines`, `mint_refines`.
- `CapCoreReparentRefinement.lean`: `slotref_eq_spec`, `opt_eq_spec`, `cell_set`, `liveAt_of_head`, `headAt_set`, `cell_eq`, `reparent_inner_body_spec`, `cell_ge`, `cell_out`, `reparent_inner_spec`, `reparent_cells`, `live_spec`, `handle_ok_spec`, `valid_lt`, `put_cells`.
- `CapCoreTotalRefinement.lean`: `loop_total`, `cast_u32_usize`, `live_ok`, `handle_ok_ok`, `table_slots_len`, `get_ok`, `put_ok`, `idx_eq`, `admits_eq`, `idx_mut_eq`, `arr_idx_eq`, `arr_update_ok`, `succ_ok`, `slotref_eq_ok`, `opt_eq_ok`, `lt_max_of_lt_4096`, `lt_max_of_lt_len`, `slots_lt`, `reparent_inner_body`, `reparent_inner_total`, `reparent_outer_body`, `reparent_total`, `pred_ok`, `is_desc_body`, `is_desc_total`, `revoke0_inner_body`, `revoke1_inner_body`, `revoke0_inner_total`, `revoke1_inner_total`, `revoke0_total`, `revoke1_total`, `returns_ok`, `derive_total`, `tick_ok`, `move_total`, `delete_total`, `revoke_total`, `core_total`.

Already proved on the Vec core, in place of the readers and writers above: `get`, `at`, `addressable` and `handle_ok` return the cell and index views (`CapCoreViewRefinement.lean`); `put_link`, `parent_of`, `link` and `unlink` never fail and change no capability (`CapCoreLinksRefinement.lean`, `CapCoreLinkOpsRefinement.lean`); `put` never fails and writes exactly one capability (`CapCorePutRefinement.lean`).

Since then, on the Vec core: Revoke refines `Formal.Cap.Step.revoke` over a well-formed derivation index (`IdxOk`), and on every outcome, `IndexBroken` included, empties the derivations of only the revoked slot (`revoke_step`, `revoke_safe`); Copy and Mint refine `Step.copy` and `Step.mint` (`copy_refines`, `mint_refines`); Move and Delete refine `Step.move` and `Step.delete` (`move_refines`, `delete_refines`).

Finding, `slot::reparent` (used by Move and Delete): its `while let Some(c) = at(tables, from).first` loop ends only if each pass takes `c` out of `from` child list. With a wrong index entry it does not: if `from` first entry names an empty slot, `unlink` finds no parent and leaves the entry, and `link` does nothing; if it names a capability whose parent is not `from`, that capability is re-pointed to `to` and the entry stays. Either way the call never returns. Revoke guards the same case with fuel, a parent-field check and a rebuild; `reparent` has none. Under `IdxOk` neither case arises, and `IdxOk` is not yet proved for every reachable state. Open: bound the loop and check `parent_of(c) == Some(from)`, or prove `IdxOk` reachable-invariant.

`reparent` now has fuel, checks the parent field of each child, rebuilds the index once and answers false on a second failure (`reparent_spec`). The index invariant, held parents and full index coverage (`CoreInv`) hold of fresh tables and are kept by every call; with the 4,096-slot and 2^32-table bounds and named classes this is `Good`, and from a `Good` state every call of `step` refines `Formal.Cap.Step` and leaves a `Good` state (`fresh_good`, `step_good`, `step_refines_good`, `CapCoreReachRefinement.lean`).

IPC transfer refines `Step.transfer` (`transfer_refines`, `CapCoreTransferRefinement.lean`), the caller `Acts` derived from the extracted IPC state. Two IPC facts are premises, and their preservation by send, receive, reply and the object lifecycle is open: `IpcRel` (the threads of the specification are the extracted ones) and `QueuesNamed` (the receiver at the head of an endpoint queue is blocked on that endpoint, not on an older object at the same queue index).

IPC send, receive and reply refine `Step.send`/`sendBlock`, `Step.recv`/`recvBlock` and `Step.reply` over the whole abstract state, tables, IPC state and clock (`send_refines`, `receive_refines`, `reply_refines`; `absI` in `CapCoreIpcAbsRefinement.lean`). Under `IpcShape` (the per-thread vectors of one length, queue heads, tails and owed replies naming threads) the transfer premise `IpcRel` holds (`ipcRel_abs`, `transfer_refines_abs`). Open: that `IpcShape`, `QueuesNamed` and `SendersNamed` hold initially and are kept by every IPC call and by `objects::sweep`.

Notification signal and wait refine `Step.signal` and `Step.wait` as forward simulations (`signal_refines`, `wait_refines`): the words of the kernel are per object index and the specification per object id, related by `NotesRel` under `OneGen` (one live object per index), both premises. Transfer keeps the core invariant (`transfer_good`), so every core and IPC call keeps `Good` and `IpcShape`, which the fresh IPC state has (`ipcShape_fresh`).

The scoreboard counts 37 functions tied to the formal model, the core step and IPC transfer, send, receive and reply among them.

### W^X: what the model covers and what it does not

`formal/Formal/Proofs/WX.lean` proves that no reachable state maps a page writable and executable. It does so by taking `perm.wx = false` as a premise of each mapping step (`mmap`, `load`, `protect`). The premise is the claim that every path writing a user leaf refuses W+X. The model has no step for one process mapping into the address space of another, so `MkPeerMap`, `MkPeerProtect` and the lazy fill of the span of a guest were covered only through the mapper they call, not by a step of their own.

On a later change those paths did refuse at the mapper:

- `MkPeerMap`, eager and lazy, and `MkPeerProtect` all install through `map_page_in_asid`, whose `is_wx_violation` check refuses W+X.
- The ELF loader `plan::build` calls `validate::input_fields`, which refuses a W+X segment before any page is mapped.

So no W+X user page was reachable there. But the peer syscalls refused late. A lazy span recorded the protection and a surface was unpinned before the mapper refused. `fix/mmap-wx` moves the refusal to the top of both syscalls, as `peer_prot::wx_refused`, before anything changes. `extraction/peer-prot` proves that rule on the extracted code: `wx_refused_iff`, true exactly when bits 0 and 1 are both set.

The gap on the code side is closed by source pins on `kernel-wx-install-pins` (`kernel_proofs/src/wx_install_pins.rs`):

- `install_mapping` and `install_mapping_in_asid` each have exactly one caller, `map.rs` and `map_in_asid.rs`, found by walking `src/`, so a new caller fails the pin.
- Each of those callers checks `is_wx_violation` before its one install.
- The two direct entry writers outside the manager, `MMU::map_single_page` and `AddressSpace::map_page`, check the same before they write.

`PolicyRefinement.is_wx_violation_iff` proves that check on the extracted code. With the pins landed, W^X for the user half of the running kernel is that theorem plus the pins, not the premise of the model alone. The bootloader identity map of low memory is W+X and kernel-only until `clear_low_half`: a stated exception.

### What blocks the rest

- **Loops.** A loop whose state is one unsigned counter is proved when the counter, the room left below its width, or the room left in a slice it walks decreases at every step (`loop.spec_decr_nat`). Loops over a range, whose safety depends on the range their caller passes, still need a bound invariant written by hand.
- **Formatting impls.** `Formatter` is an axiom in the library of Aeneas, which holds back 86 formatting impls. They are not counted: admitting that axiom would break the standard-axioms rule.
- **Atomics.** Atomic operations are modelled by when they panic (a load on Release or AcqRel, a store on Acquire or AcqRel, a fence on Relaxed), not by the value an update leaves: Aeneas passes an atomic by shared reference, so a write is not visible to its caller in this model.
- **Library calls.** `Std/External.lean` gives real definitions, with specifications, to the core functions kernel code calls and Aeneas leaves as axioms: option and boolean combinators, tuple and slice equality, slice-iterator folds, and integer conversions. The specification of a combinator asks that its closure never fail, and the prover discharges that by unfolding the closure in place.
- **Slice indexing.** Many slice-indexing functions can genuinely panic on short input. Their "may fail" result is correct, and each is listed in the run reports.
- **Large closures.** About 900 kernel files have module closures too large for a per-file crate. A sample of 40 reaches past 3,000 files, which is the whole kernel again. Reaching them needs extraction sliced by item, not by file.
- **Partial translations.** Where Aeneas skips declarations it cannot translate, the rest of its output is now kept. That brought in 124 more modules. The 56 whose partial output does not compile are dropped.

### Tried and set aside: Aeneas over the whole kernel crate

Charon reads the whole kernel crate for `x86_64-nonos` in under four minutes. Aeneas then aborts on many items in it:

- iterators over references, from both `core` and the kernel;
- trait-declaration signatures;
- some type declarations.

Three workarounds were tried. All failed:

- **Excluding modules and re-running Charon.** This costs a full build per exclusion: 48 rounds in two hours, with no batch translated.
- **Pruning failing declarations from Charon JSON output.** This converges in 28 rounds, but the dependency cascade leaves 291 of about 37,800 function declarations, and the generated `TypesExternal.lean` does not compile.
- **Batched starts with bisection.** This is bound by the same build cost.

This route needs Aeneas to handle those constructs upstream. Until then, per-file crates are the working path.
