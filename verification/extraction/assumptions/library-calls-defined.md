# Library calls: the capability table, the registry and Tide

Part of
[the library calls the extraction defines or declares](library-calls.md): the
calls of the capability table and the Tide direct-read rules, defined rather
than assumed, and the registry index of the allowlist, opaque by design.

## Library calls in the capability table, defined rather than assumed

`CapTable`, the extraction of `src/syscall/contract/cap_table` with the token
type and the checks it reads, calls four standard-library functions Aeneas has
no model for. They are not axioms here. `CapTable/FunsExternal.lean` defines
each by the behaviour the Rust standard library documents, as
`Policy/FunsExternal.lean` defines `ok_or`:

- **`Option::is_none_or`**: true on `None`, the result of the function on `Some`;
  `CapabilityToken::not_expired` is `is_none_or`.
- **`Option::or_else`**: the option itself when `Some`, the closure result
  when `None`. The table chains its ten groups with it.
- **`Iterator::all`** over a slice iterator: the closure is called on each
  remaining element in order, stopping at the first that decides;
  `CapabilityToken::grants_all` is `all`.
- **`Vec::is_empty`**: the length is zero.

A definition is trusted the standard-library model of the way Aeneas is: a
reader checks it against the Rust documentation, and it cannot make Lean
inconsistent. The kernel clock, `time::timestamp_millis`, is declared without
a body in the extraction root and is a Lean `opaque` constant, which asserts
only that a reading exists and adds no axiom. A process token has no expiry,
and `is_valid_spec` takes that as its hypothesis, so no theorem about a
process token depends on what the clock returns.

## The registry index of the allowlist, opaque by design

`Allowlist`, the extraction of `src/syscall/contract/allowlist/{set,decide}.rs`,
translates the registry index `syscall::abi::index` opaque. Its hash table
and its slot count are statics built by `const fn` at compile time, which
Aeneas does not translate. In `Allowlist/FunsExternal.lean`, `COUNT` and
`slot_of` are Lean `opaque` constants and add no axiom. Every allowlist
theorem is stated for whatever count (up to the 192 bits of the bitmap) and
whatever lookup they are, so none depends on the contents of the table. The index
is tested on the host in kernel_proofs `syscall/index_tests.rs`.
`usize::div_ceil`, which sizes the bitmap, is defined there by its documented
behaviour.

## Tide direct-read rules, defined rather than assumed

`ImportRead`, the extraction of the bounds rule
(`src/hardware/block_device/import_read_rule.rs`) and the lend rule
(`src/hardware/broker/dma/import/lend_rule.rs`), calls two standard-library
functions Aeneas has no model for. `ImportRead/FunsExternal.lean` defines
each by the behaviour the Rust standard library documents; neither is an
axiom:

- **`u64::div_ceil`**: the quotient rounded up, failing on a zero divisor
  as Rust panics on one. `div_ceil_val` in `ImportReadRefinement.lean`
  proves the definition computes `a / b` plus one when there is a
  remainder, and every bound on sectors and pages rests on that.
- **`Option::ok_or`**: `Some` to `Ok`, `None` to the error given, as
  `Policy/FunsExternal.lean` defines it.

`tools/ratchets/stated_externals.py`, run with `stated_axioms.py`, fails
when a hand-made definition under the extraction is not named here.
