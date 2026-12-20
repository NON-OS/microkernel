# A reproducible Poseidon instance: claims and reproduction

This page states what the instance claims and does not, how to reproduce it, and what implementers of other systems need.

## What this does and does not claim

**Does:** every parameter is reproducible from this specification; the diffusion matrix
is MDS by theorem; the S-box is a permutation by a computed coprimality fact
that is machine-checked in `lean/Zkolang/Hash.lean`; the round count strictly
dominates the published schedule for this shape.

**Does not:** this instance has not been independently cryptanalysed. Deriving
constants honestly removes the question "were these chosen adversarially" and
leaves the question "is this instance strong", which only analysis answers.
The margin argument of [why all-full rounds](poseidon-spec-instance.md#why-all-full-rounds) is a comparison to a published schedule, not a proof
of resistance. Anyone deploying this in an adversarial setting should either
commission that analysis or use a published instance, and the crate itself uses
a published instance everywhere the circuit does not force a smaller width.

## Reproducing it

```
cargo test -p nonos-stark --lib
cargo run --release --bin soundness -- /tmp/s.json
```

The first checks the permutation against the vectors of the crate; the second prints
the round count and the parameters actually compiled in, so a reader can
confirm the numbers of this specification match the code rather than the intention.

## For implementers of other systems

If you take one thing from this specification, take the rule rather than the constants:
derive your round constants from a hash of a public domain string, and choose a
diffusion matrix whose MDS property is a theorem rather than a test result.
Both cost nothing at runtime, both remove a class of "trust the author"
objections permanently, and neither requires anyone to adopt this crate.
