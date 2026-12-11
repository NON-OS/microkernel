# What the proofs cover, and their limits

Part of [DEPTH.md](../DEPTH.md).

## W^X

`formal/Formal/Proofs/WX.lean` proves that no reachable state maps a page
writable and executable, taking `perm.wx = false` as a premise of each
mapping step (`mmap`, `load`, `protect`). The premise is the claim that
every path writing a user leaf refuses W+X. The model has no step for one
process mapping into the address space of another; `MkPeerMap`,
`MkPeerProtect` and the lazy fill of the span of a guest are covered through
the mapper they call and their own early refusal:

- `MkPeerMap`, eager and lazy, and `MkPeerProtect` refuse W+X at the top of
  the syscall with `peer_prot::wx_refused`, before anything changes, and
  install through `map_page_in_asid`, whose `is_wx_violation` check refuses
  it again. `extraction/peer-prot` proves the rule on the extracted code:
  `wx_refused_iff`, true exactly when bits 0 and 1 are both set.
- The ELF loader `plan::build` calls `validate::input_fields`, which
  refuses a W+X segment before any page is mapped.

Source pins in `kernel_proofs/src/wx_install_pins.rs` hold the code side:

- `install_mapping` and `install_mapping_in_asid` each have exactly one
  caller, `map.rs` and `map_in_asid.rs`, found by walking `src/`, so a new
  caller fails the pin.
- Each of those callers checks `is_wx_violation` before its one install.
- The two direct entry writers outside the manager, `MMU::map_single_page`
  and `AddressSpace::map_page`, check the same before they write.

`PolicyRefinement.is_wx_violation_iff` proves that check on the extracted
code. W^X for the user half of the running kernel is that theorem plus the
pins. The bootloader identity map of low memory is W+X and kernel-only
until `clear_low_half`: a stated exception.

## Limits of the kernel model

What `formal/` does not cover, so no theorem is read as more than it says.

What the model does not cover, stated so no theorem is read as more than it
says.

1. **The grant envelope is read, not executed, end to end.** The decision
   `grant_rule::grant_decision` runs on the host; the PCB field, its set-once
   record at spawn and the lookups of the handler are kernel code the model
   transcribes. Processes with no recorded envelope (kernel-created
   processes, threads) have a zero envelope, so nothing can be granted to
   them.
2. **Capsules only.** Kernel-created processes (`create_process_with_parent`
   with `AMBIENT_CAPS`, pid 1), threads (`spawn_thread_parked`, which carry
   the process word) and foreign Linux peers (`process::foreign`, the
   MkPeer* calls) are outside the model.
3. **Spawn is one step.** The real spawn creates the process with inherited
   ambient bits, then installs the manifest word. The model treats it as
   atomic because `install::finish` calls `install_caps` before
   `add_to_run_queue`, so no user instruction runs on the inherited word.
4. **Admission composition is transcribed.** The bit rules run on the host;
   the order `preflight::run` composes them in, and `dispatch::run`
   signature loop (`sigOk`), are read from the source, not executed.
5. **Tokens.** Only subject, epoch, word and allowlist are modelled.
   Signature, boot session, ASID and expiry checks are taken to pass for the token of the capsule; tokens minted by `new_token` carry no expiry, so
   `is_valid` is the non-empty test. The MAC of the token is checked once, when
   the allowlist is derived, and a token that fails it gets the empty list
   (with `nonos-syscall-token-mac-every-call`, on every call as well); the model does not distinguish the two
   modes, since it takes the MAC check to pass either way.
6. **Handlers.** The handlers with an effect in the model are grant, revoke,
   mmap, munmap, IPC send and the four surface calls. Every other handler is
   `Handler.other`: its effect on state outside the model is not checked.
   Device memory (MMIO, DMA, PIO), IRQs and the device broker are not in the
   frame model.
7. **Surface registry.** Receivers are pids in the model and thread groups in
   the code (`holder_of`, `same_process`). The share limits (`NAMED_MAX`,
   `MAX_RECEIVERS`) are left out, which only adds behaviours, so the
   theorems still hold for the code.
8. **Paging.** One leaf per (pid, address); no page sizes, no kernel half,
   no TLB. The W^X refusal of every leaf writer is read from the source; the
   refusal rules and the leaf encoders run on the host.
9. **Concurrency.** Steps are atomic. Locks, atomics and SMP interleavings
   are not modelled.
10. **Words.** the words of the model are unbounded `Nat`; the code are `u64`.
    The generator refuses a bit at or above 64.
11. **Teardown** frees private frames at once; the code deferred reclaim
    and zeroing are covered by `verification/lean` Zeroization, not here.

## Limits of the extraction

- **Loops.** A loop whose state is one unsigned counter is proved when the
  counter, the room left below its width, or the room left in a slice it
  walks decreases at every step (`loop.spec_decr_nat`). A loop over a range
  whose safety depends on the range its caller passes needs a bound
  invariant written by hand.
- **Formatting impls.** `Formatter` is an axiom in the library of Aeneas; the
  formatting impls that reach it are not counted, since admitting it would
  break the standard-axioms rule.
- **Atomics.** Atomic operations are modelled by when they panic (a load on
  Release or AcqRel, a store on Acquire or AcqRel, a fence on Relaxed), not
  by the value an update leaves: Aeneas passes an atomic by shared
  reference, so a write is not visible to its caller in this model.
- **Library calls.** `Std/External.lean` gives real definitions, with
  specifications, to the core functions kernel code calls and Aeneas leaves
  as axioms: option and boolean combinators, tuple and slice equality,
  slice-iterator folds and integer conversions.
- **Slice indexing.** Many slice-indexing functions panic on short input.
  Their "may fail" result is correct, and each is listed in the run reports.
- **Large closures.** About 900 kernel files have module closures too large
  for a per-file crate; reaching them needs extraction sliced by item.
- **Whole-crate extraction.** Charon reads the whole kernel crate for
  `x86_64-nonos`; Aeneas aborts on iterators over references, trait
  declaration signatures and some type declarations in it, so the
  extraction unit is the per-file crate.
