# Library calls the extraction defines or declares

The standard-library and kernel calls Aeneas has no model for, crate by crate:
each is defined here by its documented behaviour, or declared opaque and kept
out of the axiom profile of every theorem. This page is part of the register
[`ASSUMPTIONS.md`](../ASSUMPTIONS.md); `tools/ratchets/stated_externals.py`
and `stated_axioms.py` read both.

## Standard-library calls in the ELF bounds check

`program_header_bounds` makes four calls Aeneas has no model for, and each is
emitted into `Elf.lean` as an opaque axiom. They are in the profile of every
theorem in `NonosExtraction.ElfBoundsRefinement`, because they are in the
the definition of the function, 5 uses each.

- **`Usize.Insts.CoreConvertTryFromU64TryFromIntError.try_from`**
  (`nonos_elf.Usize.Insts.CoreConvertTryFromU64TryFromIntError.try_from`).
  `usize::try_from(u64)`. Aeneas models the same conversion for other widths as
  `core.num.tryFromUScalar`; this instance is missing from its name table.
- **`core.result.Result.map_err`** (`nonos_elf.core.result.Result.map_err`).
  `Result::map_err`.
- **`core.option.Option.ok_or`** (`nonos_elf.core.option.Option.ok_or`).
  `Option::ok_or`. The policy crate gives it its four-line definition in
  `Policy/FunsExternal.lean`; here it stays opaque.
- **`core.mem.size_of`** (`nonos_elf.core.mem.size_of`). The size of a type, which
  is the layout decision of the compiler.

None is a proof axiom. Each declares only that a function of the given type
exists, with no equation about what it returns. A theorem that needs the behaviour
takes it as a named hypothesis in its own statement (`TryFromIsTheConversion`,
`MapErrMapsTheError`, `OkOrIsTheMatch`, `ProgramHeaderIsFiftySixBytes`), so the
dependency is visible where the theorem is used rather than only here. The bound a
caller relies on, `accepted_table_is_inside_the_file`, takes only the weakest: that
`ok_or` never returns a value it was not given.

## Standard-library calls in the TSC conversion and the battery call

`scale` in `sys::timer::tsc::convert` widens to `u128`, multiplies, divides,
and narrows back with a saturating fallback. `sys_battery_status` compares the
the answer of firmware, an `Option<bool>`, with `Some(false)`. Aeneas has no model
for three of the library calls this takes, and emits each as an opaque axiom.

- **`U64.Insts.CoreConvertTryFromU128TryFromIntError.try_from`**, 5 uses.
  `u64::try_from(u128)`, the narrowing in `scale`. Aeneas models the same
  conversion for other widths as `core.num.tryFromUScalar`; this instance is
  missing from its name table, as `usize::try_from(u64)` is above.
- **`core.result.Result.unwrap_or`**, 5 uses. `Result::unwrap_or`, which turns
  a failed narrowing into `u64::MAX`.
- **`core.option.Option.Insts.CoreCmpPartialEqOption.eq`**, 1 use.
  `PartialEq` for `Option<bool>`, in `sys_battery_status`.

The uses are the wrapper theorems of `SysTimerTscConvertRefinement` (five
conversions that call `scale`) and of `SyscallMicrokernelBatteryRefinement`,
which reach the calls only through the definitions they unfold to `rfl`. None
is a proof axiom: each declares only that a function of the given type exists.
No theorem claims what `scale` returns on overflow or what the battery call
returns, and none will until these have models or the claim names the behaviour
as a hypothesis.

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

## Library calls declared opaque in the older crates

Seven crates written by `regen.py` declare a library function they call as a
Lean `axiom` with its Rust signature and no body. Such a declaration says only
that a function of that type exists; it cannot make Lean inconsistent, and a
theorem that used it would show it in its axiom profile, which
`stated_axioms.py` checks. Where a theorem needs the behaviour, it takes it as
a named hypothesis instead, as `CtSelectClzRefinement.lean` does for
two-complement negation.

- `DriversPciStatsPciStats/FunsExternal.lean`: `BTreeMap::new` and
  `BTreeMap::default`, the empty map; no theorem reads the contents of the map.
- `Elf/FunsExternal.lean`: `core::mem::size_of`, the size of a type in bytes;
  the ELF theorems are about header fields, not layouts.
- `IrqReserved/FunsExternal.lean`: `Atomic::fetch_or`, the atomic OR that
  reserves a vector bit; its effect on memory is outside the model.
- `MemoryBuddyAllocStatsRecord/FunsExternal.lean` and
  `NonosInboxStats/FunsExternal.lean`: `Atomic::compare_exchange_weak`, the
  statistics counters' retry loop; the value of a counter is not a proof
  obligation.

## Vec operations defined in the shared library

`NonosExtraction/Std/VecOps.lean` defines `Vec::is_empty` (the length is
zero), `Vec::pop`, `Vec::remove`, `Vec::swap_remove` and `Vec::retain` by
the behaviour the Rust standard library documents. The shared library
imports it, and `module_crate.py` and `regen.py` take these definitions in
place of an axiom per module, so no extracted module declares them.

`NonosExtraction/Std/NumOps.lean` defines `wrapping_neg` on `u8`, `u32` and
`u64`: the word `0 - x` modulo two to the width.
The constant-time theorems over `ct_is_zero_u64` and `ct_clz_u64`
(`CtSelectClzRefinement.lean`) use that definition and take no hypothesis
about it.

`NonosExtraction/Std/TupleOps.lean` defines the `PartialEq` the standard
library derives for 3- and 4-tuples: field by field, front to back,
stopping at the first field that differs.
