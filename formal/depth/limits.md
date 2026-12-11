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
