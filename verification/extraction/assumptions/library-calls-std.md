# Library calls: the ELF bounds check, the TSC and the battery

Part of
[the library calls the extraction defines or declares](library-calls.md): the
standard-library calls of the ELF bounds check, the TSC conversion and the
battery call.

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
