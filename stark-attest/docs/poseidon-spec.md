# A reproducible Poseidon instance over Goldilocks

This page fully specifies the width-8 Poseidon permutation this crate proves
inside its AIR, in enough detail that a reader can regenerate every constant
from scratch and check the implementation against their own. It is written to
be useful outside this project, because the property it demonstrates is one
most deployed algebraic hashes lack: **every parameter is derived by a rule you
can rerun, not copied from a table you have to trust.**

The width-12 permutation used outside the circuit (Merkle commitments, the
Poseidon transcript) is a different instance and deliberately not this one: it
uses the published Plonky2 and hadeshash constants for Goldilocks, checked
against reference vectors. Reusing a published instance where one exists is the
right default. This page is about the case where none did.

## The problem this addresses

A Poseidon instantiation is a field, a width, an S-box, a round count, a round
constant schedule and a diffusion matrix. Papers specify the first four
precisely and then, for the last two, most deployments ship a table of several
hundred field elements produced by a script that is either unpublished, no
longer runs, or subtly different from the one described. A reviewer who wants
to know whether a constant is adversarially chosen has no way to check without
reimplementing an undocumented generator.

That is a bad position for a primitive whose security argument depends on the
constants having no structure. The fix is not more constants; it is a rule.

## Parts

- [The instance: all-full rounds, the Cauchy diffusion matrix and hashed round constants](poseidon-spec-instance.md)
- [What this does and does not claim, reproducing it, and notes for other systems](poseidon-spec-claims.md)
