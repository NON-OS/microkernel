# Proving the NØNOS kernel core: holding the model to the code

This page covers how the model is held to the Rust it describes.

## From the model to the code

Until this step the five properties were proved about the model, and the
model was held to the code by a generator and by tests. A test checks the
inputs it is given, and a generator can have a bug. For the capability table
and the allowlist bitmap, both are now backed by a proof about the code
itself.

![From the Rust to the model](../media/diagram-formal-refine.svg)

*Figure 8. From the Rust to the model. Sources: [`verification/extraction/lean/NonosExtraction/CapTableRefinement.lean`](../../verification/extraction/lean/NonosExtraction/CapTableRefinement.lean), [`AllowlistRefinement.lean`](../../verification/extraction/lean/NonosExtraction/AllowlistRefinement.lean).*

`verification/extraction/sweep/cap_table` builds the kernel source
`src/syscall/contract/cap_table`, the token type and every `can_*` check it
reads, by `#[path]` from the kernel tree. Charon lowers that code and Aeneas
translates it into `verification/extraction/lean/CapTable`. The theorem
`NonosExtraction.CapTable.is_allowed_is_the_model` then states, for every
syscall the kernel defines, every launcher answer and every process token:

```lean
syscall.contract.is_allowed t n l =
  ok (Formal.capTableAllows (word t.permissions.val) l (tag n))
```

The left side is the code rustc compiles, translated. The right side is the
function the gate theorem in `formal/` is stated over. `word` is the
capability word the list of a token stands for, and `bit_is_two_pow` proves that
it is the word `Capability::bit` in the kernel builds. `tag` is the
ABI number of the syscall, read from the discriminant of the enum. A process token
carries no expiry, and the theorem takes that as its one hypothesis.

The allowlist the gate actually consults is proved the same way.
`verification/extraction/sweep/allowlist` extracts
`src/syscall/contract/allowlist/set.rs` and `decide.rs`. Each process keeps
two bitmaps over the slots of the registry, one answer for a caller that launches
apps and one for a caller that does not. `AllowlistRefinement` proves that
`plain` and `launcher` read bit `s % 64` of word `s / 64`, and that a slot
past the count is refused. It proves that `set` raises exactly the bits it
is asked to and leaves every other slot answer as it was, which is the
step `derive` repeats once per registered slot. `EMPTY`, the list a token
gets when its MAC check fails, permits nothing. `allowed` refuses a number
with no registry slot, and otherwise reads the map the standing of the caller
selects. The hash table of the registry is built by `const fn` at compile time
and Aeneas does not translate it. The theorems are stated for any slot
lookup and any count that fits the bitmap, so they do not depend on it.

The capability-table proof needed three changes.

The first was to one kernel signature. `cap_table::is_allowed` took the
launcher answer as a function pointer, which Aeneas cannot translate. Every
caller passed a constant: the allowlist asks once with each answer, and the
deny-kill path always answers yes. The parameter is now a `bool`. The live
question is still asked lazily, in `allowlist::decide`, which the change does
not touch. `kernel_proofs` passed all 2,056 tests before and after, and the
generated tables came out byte for byte the same.

The second was to define five library calls instead of assuming them. The
table chains its ten groups with `Option::or_else`. `grants` is
`Iterator::any`, `is_valid` uses `Option::map_or` and `Vec::is_empty`, and
the checks that need several capabilities use `Iterator::all`. Aeneas has no
model for these and emits each as an axiom unless it is given one.
`CapTable/FunsExternal.lean` defines each by the behaviour the Rust
documentation states. A definition cannot make Lean inconsistent, and each is
a few lines a reader can hold against the documentation.

The third was to make the model build on both Lean releases. `formal/` is
pinned to Lean 4.15 and the extraction project to 4.30, and two core lemmas
changed names between them. `formal/Formal/Bits.lean` now proves those two
facts itself, so the extraction project imports the model unchanged.

The proof is one theorem per syscall. `tools/extraction/cap_table_rows.py`
writes the 190 rows from the extracted enum and the table of the model, ten to a
module, and lake checks the 19 modules side by side. Each row is handed its model
entry, which Lean checks against the table by `rfl`. A shared tactic then
unfolds the extracted table and the token checks down to membership in the
list of the token, and compares the two sides. CI reruns the script with
`--check`, so a syscall or capability added to the kernel fails the build
until its row is written and proved.

The kernel clock is the one item left opaque. It is declared without a body
in the extraction root, so in Lean it is an `opaque` constant. That asserts
only that a clock reading exists and adds no axiom. No theorem about a
process token depends on what the clock returns.
