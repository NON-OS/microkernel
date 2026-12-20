# Library calls: the older crates and the shared library

Part of
[the library calls the extraction defines or declares](library-calls.md): the
calls the older crates declare opaque, and the Vec operations the shared
library defines.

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
