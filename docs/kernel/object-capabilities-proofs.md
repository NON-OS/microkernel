# Object capabilities: what is proved

The capability core is the part of the NONOS kernel with the strongest
proofs. This page says what they state, which code they hold for, and where
they stop. The full row with every theorem is F-6 in
[the 0.9.4 formal table](../release/0.9.4/formal.md).

## Properties of the specification

`Formal.Cap` is the specification of the core, in Lean. Its headline
theorems hold over every reachable state and every platform
([`formal/Formal/Cap/Headline.lean:10-18`](../../formal/Formal/Cap/Headline.lean#L10-L18 "reachable state")):

| Theorem | What it says |
|---|---|
| `capability_integrity` | every capability is to an object the kernel created, of its kind, with no right it was created without ([`Headline.lean:29-33`](../../formal/Formal/Cap/Headline.lean#L29-L33 "capability_integrity")) |
| `derived_within_ancestor` | a derived capability never exceeds any ancestor ([`Headline.lean:43-45`](../../formal/Formal/Cap/Headline.lean#L43-L45 "derived_within_ancestor")) |
| `derivation_acyclic` | no slot is derived from itself ([`Headline.lean:58-59`](../../formal/Formal/Cap/Headline.lean#L58-L59 "derivation_acyclic")) |
| `ceiling_respected` | the class mask of every process stays inside its ceiling ([`Headline.lean:68-71`](../../formal/Formal/Cap/Headline.lean#L68-L71 "ceiling_respected")) |
| `revocation_complete` | after a revoke, nothing derived from the slot remains ([`Headline.lean:182-184`](../../formal/Formal/Cap/Headline.lean#L182-L184 "revocation_complete")) |
| `authority_from_authority` | no step makes authority to an existing object out of nothing ([`Headline.lean:239-243`](../../formal/Formal/Cap/Headline.lean#L239-L243 "authority_from_authority")) |
| `badge_origin` | a badge appears only by minting ([`Headline.lean:329-335`](../../formal/Formal/Cap/Headline.lean#L329-L335 "badge_origin")) |

On top of them, `authority_confinement` states that if every edge of the
authority graph is inside a policy closed under transfer before a step, every
edge to an object that existed before is inside it after
([`formal/Formal/Cap/Confine.lean:130-134`](../../formal/Formal/Cap/Confine.lean#L130-L134 "authority_confinement")).
`noninterference` states that processes outside a separated set, whatever
they do or leave undone, do not change what the set sees. Its premises say
what it does not cover: the set shares no object, mapped memory or owed
reply with the outside, and the model has no time, no scheduler order, no
devices and one processor
([`formal/Formal/Cap/Noninterference.lean:9-24`](../../formal/Formal/Cap/Noninterference.lean#L9-L24 "noninterference")).

On their own these say nothing about the kernel. The header of the file says
so: they hold for the kernel only once the Rust is proved to refine `Step`
([`formal/Formal/Cap/Headline.lean:17-18`](../../formal/Formal/Cap/Headline.lean#L17-L18 "refinement")).

## The refinement to the running code

The core is extracted from its Rust source to Lean with Charon and Aeneas,
and the extracted functions are proved against the specification.
`run_refines` states that from a good state, every call of
`capabilities::core::life::run` that returns `Ok` is one step of the
specification, and a refused call changes nothing
([`verification/extraction/lean/NonosExtraction/CapCoreLifeRunRefinement.lean:35`](../../verification/extraction/lean/NonosExtraction/CapCoreLifeRunRefinement.lean#L35 "run_refines")).
`boot_runs` carries it from the booted kernel: the state after init opens
its table abstracts to the boot state of the specification, and every run of
core entries from there stays in reachable states
([`verification/extraction/lean/NonosExtraction/BootRunsRefinement.lean:24`](../../verification/extraction/lean/NonosExtraction/BootRunsRefinement.lean#L24 "boot_runs")).
Creation, thread join and leave, process close and the class mask change
are refined the same way; the F-6 row names each theorem and its file.

The system calls reach that code directly: the table calls go through
`capabilities::held::run`, the extracted `life::run` under the core lock
([`src/syscall/microkernel/capability/objects.rs:40-45`](../../src/syscall/microkernel/capability/objects.rs#L40-L45 "held::run")).

## Where the proofs stop

- The F-6 row is partial. The order of the process table and exit code
  around the core is a model, not extracted code
  ([`docs/release/0.9.4/formal.md:14`](../release/0.9.4/formal.md "F-6")).
- No theorem covers two cores running the core at once; multicore is row
  F-8 ([`docs/release/0.9.4/formal.md:16`](../release/0.9.4/formal.md "F-8")).
- Functional correctness covers the capability core only, not the rest of
  the kernel, the older capability word and its check included
  ([`docs/release/0.9.4/formal-properties.md:13`](../release/0.9.4/formal-properties.md "capability core only")).

How to run the proofs yourself: [Reproduce the proofs](../build/reproduce-the-proofs.md).
