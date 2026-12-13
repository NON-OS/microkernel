# What the extraction tier assumes

Every theorem under `verification/extraction` depends on the three standard of Lean
axioms, `propext`, `Classical.choice` and `Quot.sound`, and on nothing else
except the entries below. `tools/ratchets/stated_axioms.py` fails the build when
an axiom appears that is not listed here, so this file cannot silently fall
behind the corpus.

None of these is a proof axiom. Nothing here asserts that a theorem is true. They
are either models of code outside the kernel that Aeneas declines to translate,
or one mechanised decision procedure. The distinction matters: a proof axiom
would let us prove anything, while an opaque model only means a theorem says
nothing about what that model does.

The core corpus under `verification/lean` carries none of this.
`proof-corpus-root.sh` refuses to emit a root when any axiom outside the standard
three is present, so the release identity is unaffected by everything below.

## The decision procedure

**`<theorem>._native.bv_decide.ax_N`**, no theorem. `bv_decide` checks an LRAT
certificate as compiled code rather than in the Lean kernel, and each use that
reaches the solver adds an axiom of this shape. The last three
(`borrow_decides_less_than` and the two comparisons built on it, `Closure.lean`)
are now proved in the kernel, and the mask identities bit by bit
(`MaskBits.lean`). `stated_axioms.py` still recognises the shape, so a new use
has to be stated here before it lands.

## Atomics

**`core.sync.atomic.*`**, the largest group: `Atomic` itself, the `Align1`,
`Align4` and `Align8` markers, and `new`, `load`, `store`, `fetch_add`,
`fetch_sub`, `fetch_or` and `compare_exchange_weak` across the `Bool`, `U8`,
`U32`, `U64` and `Usize` instantiations.

Aeneas does not model shared mutable state, so every atomic is opaque. A theorem
about a function that loads an atomic says what the function does with whatever
the load returned, and says nothing about ordering, visibility or races.

This is a real limit and it is why the concurrency claims of the kernel are not made
here. Where a property depends on what two processors observe, the statement
belongs in the core corpus over an explicit model, as
`Nonos.PerCpuAsid` and `Nonos.ApBringup` do.

**`core.sync.atomic.compiler_fence`** and its re-export
**`nonos_ct.core.sync.atomic.compiler_fence`** are in this group but worth naming
separately. The fence emits no instruction and cannot fail; it constrains the
compiler, not the machine. Being opaque here is exactly why a value-level proof
cannot see the difference between a constant-time comparison that has one and one
that does not, which `NonosExtraction.CtEq` states rather than works around.

## Processor identification

**`core.core_arch.x86.cpuid.__cpuid`** and
**`core.core_arch.x86.cpuid.__cpuid_count`**, 10 uses.

What `CPUID` returns is the business of the processor. The theorems that depend on
these say what the kernel does with the result: which bit of `edx` a Spectre
probe reads, and that the six probes read six distinct bits. They do not and
cannot say that a given part sets a given bit.

## Arithmetic and allocation left opaque

- **`core.num.Usize.saturating_mul`**, 2 uses. Saturating multiplication.
- **`core.hint.spin_loop`**, 1 use. A scheduling hint that emits a pause
  instruction and has no value.
- **`alloc.string.String.new`**, 2 uses. Allocation, which Aeneas models as
  opaque because the allocator is not in the extracted set.
- **`core.num.U64.count_ones`**, 1 use. Population count.
- **`core.num.Usize.div_ceil`**, 1 use. Division rounding up.
- **`core.num.U64.div_ceil`**, 2 uses, and **`core.num.U64.saturating_mul`**,
  1 use. Division rounding up and saturating multiplication on 64-bit words,
  in crates added by the 2 November 2026 sweep.
- **`core.num.U32.is_power_of_two`**, 2 uses. The library power-of-two test.
- **`core.ops.range.RangeInclusive.contains`**, 1 use. Membership in an
  inclusive range.
- **`core.slice.iter.Iter.Insts.CoreIterTraitsIteratorIteratorSharedAT.any`**,
  2 uses. `Iterator::any` over a slice, in AcpiOwnerGate and in the loader
  `covers`. `ElfRefinement.a_wrapping_write_is_refused` reaches it by
  unfolding `covers` and holds whatever it computes: a write whose end wraps
  returns before the call.
- **`core.slice.Slice.partition_point`**, 2 uses, in the IOVA holes and the
  user DMA window. `give_back_top_spec` and `give_back_skip_spec` reach it by
  unfolding `give_back` and hold whatever it computes: neither path calls it.

None of these is used by a theorem beyond the generated forwarding theorems,
which hold by `rfl` whatever the opaque function computes.
- **`core.option.Option.map`**, 1 use, and **`core.slice.Slice.first`**, 2
  uses. Library combinators Aeneas has no model for in these crates.
- **`alloc.collections.btree.map.BTreeMap`**, 3 uses, with
  **`alloc.collections.btree.map.BTreeMapKVGlobal.new`**, 1 use, and
  **`alloc.collections.btree.map.BTreeMapKVGlobal.Insts.CoreDefaultDefault.default`**,
  1 use. The map type and its constructors, opaque for the same reason as
  `String::new`: the allocator is not in the extracted set.

Each only declares that the function exists, with no equation about what it
returns, so a theorem that reaches one says nothing about the result of that call.

## Library calls of the grant check, under named hypotheses

- **`core.slice.Slice.binary_search`**, used by `recall_refines` and
  `check_refines`, **`core.slice.Slice.sort_unstable`** and
  **`alloc.vec.Vec.dedup`**, used by `narrow_refines`. Library calls of
  src/thought/grant that Aeneas has no model of, each declared with no
  equation. What the theorems need of them is not an axiom: each theorem takes
  it as a hypothesis, stated only over input sorted with no repeats.
  `BinarySearchFinds`: `binary_search` returns `Ok` exactly for a member.
  `SortKeepsSorted`: `sort_unstable` leaves the slice as it is.
  `DedupKeepsDistinct`: `dedup` leaves the vector as it is. Each is what the
  Rust standard library documents for that input.

## Library calls of the box write check, under named hypotheses

- **`core.slice.Slice.starts_with`**, used by `under_refines`, and
  **`Iterator::any`** on a slice iterator, used by `may_write_refines`. Library
  calls of userland/capsule_linux boxed/folders.rs that Aeneas has no model
  of. `StartsWithIsPrefix`: `starts_with` on bytes is the prefix test.
  `AnyIsAny`: `any` answers whether the closure says yes of some element, for
  a closure that keeps its state. Each is what the Rust standard library
  documents.

## Library calls, crate by crate

The calls each crate makes that Aeneas has no model for, and how each is
defined or declared, are on [`assumptions/library-calls.md`](assumptions/library-calls.md).

## Adding one

If a new axiom appears, the gate fails and the fix is to add it here with what
it models and why it is not a proof axiom. Do not widen the gate to make it
pass. A proof axiom appearing is a hole, and the gate failing is correct.
