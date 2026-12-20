# Library calls the extraction defines or declares

The standard-library and kernel calls Aeneas has no model for, crate by crate:
each is defined here by its documented behaviour, or declared opaque and kept
out of the axiom profile of every theorem. This page is part of the register
[`ASSUMPTIONS.md`](../ASSUMPTIONS.md); `tools/ratchets/stated_externals.py`
and `stated_axioms.py` read both.

## Parts

- [Standard-library calls in the ELF bounds check, the TSC conversion and the battery call](library-calls-std.md)
- [The capability table, the registry index and the Tide rules](library-calls-defined.md)
- [Calls declared opaque in the older crates, and Vec operations of the shared library](library-calls-older.md)
