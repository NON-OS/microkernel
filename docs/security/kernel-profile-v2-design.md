# Kernel attestation profile v2: the gates today, the change, size and gas

This page covers where the gates stand today, what v2 changes, and what the change costs in proof size and verification gas.

## Where the gates are today

The kernel capsule and self-attestation gates and the bootloader check
verify with `nox_verify` from NON-OS/STARKs, which `Cargo.lock` now pins at
commit `d3997a706a49f8dddbea4369460d07e9b16ab4f5`
([`nox_verify`](../../Cargo.lock#L469-L471 "nox_verify")). Figures in this
section are from commit `a41bb8bb0dacfea614acc6fb500d0b96abd78d2b`, the pin
when they were taken: the `PARAMS.md` of that commit (section 3),
`12-soundness.md` in its `docs` directory (sections 1 and 2) and its `spec/attest/` proofs.

| | attestation point |
|---|---|
| queries | 26 |
| rate | 2^-6 (extra blowup 5), radix-8 FRI fold |
| grinds | query 28 bits (8 chunks), DEEP 19, each fold 21 |
| challenge field | Fp2, about 2^128 |
| FRI domain | 2^23 |
| query phase | about 100 bits (26 x 2.778 + 28 = 100.2) |
| provable, round by round | 80, held by the radix-8 fold rounds (80.1) and the DEEP batch (80.9) |
| conjectured | 184 |
| proof size, measured | 115,024 B (`spec/attest/kernel/proof.bin`), 114,576 B capsule, 115,280 B bootloader |

The release target is at least 100 provable bits, with the commit-phase
error included, and at least 128 conjectured. The query phase already meets
it; the fold and DEEP rounds do not, because their error divides by the size
of the challenge field.

## What v2 changes

**Fp4 challenges.** Every challenge drawn from Fp2 today (the composition
coefficients, the out-of-domain point, the DEEP coefficients and every fold
challenge) is drawn from `Fp4 = Fp2[Y]/(Y^2 - u)`, `u^2 = 7`, about 2^255
elements. `Y^2 - u` is irreducible because `N(u) = -7` is a non-residue
modulo `p`. A reference implementation with that check in its tests is
[`stark-attest/crates/stark-core/src/field/fp4.rs`](../../stark-attest/crates/stark-core/src/field/fp4.rs#L25-L27 "irreducible") (frozen).

**The rounds, recomputed.** The published Johnson term at rate 2^-6 over 2^23
is `(m + 1/2)^7 N^2 / (3 rho^(3/2) |F|)` with `m = 3`: 61.9 bits on one line
with Fp2 (`Shield.Launch.one_line_bare_61_9`). With `|F| = p^4` it gains
`log2(p^2)`, about 128 bits. These are estimates from that formula, not yet
machine-checked: every Fp4 figure below, and every "about 128 bits gained", is an
estimate until the Lean statements `Shield.RoundByRound.*` and `Shield.Launch`
are restated for `p^4`, which is the work of FORMAL.

| round | Fp2 today | Fp4, estimated until restated in Lean | grind needed |
|---|---:|---:|---|
| composition coefficients | about 120 | about 248 | none |
| out-of-domain point | above 110 | above 238 | none |
| DEEP coefficients | 80.9 with 19-bit grind | about 190 with none | none |
| each radix-8 fold | 80.1 with 21-bit grind | about 187 with none | none |
| query phase, 26 queries | 100.2 | 100.2 | 28 bits, kept |

Provable becomes the query phase, 100.2 bits; conjectured stays 184. The
margin over 100 is 0.2 bits. Option: 27 queries give 26 x 2.778 + 2.778 +
28 = 103.0 provable and 190 conjectured at the openings of about one more query.
The release chooses; this page recommends 27 for the margin. The DEEP and
fold grinds can be dropped, which saves prover time; keeping them changes no
figure above.

## Size and gas

Fp4 doubles the bytes of every extension-field value in a proof (the
out-of-domain frame, the DEEP values and the FRI openings) and leaves every
Merkle digest and the shared paths of format 7 as they are. From the 115 KB
proof, v2 is estimated at 140 KB to 165 KB at 26 queries; the exact figure
comes from the v2 prover, not from this page.

| | v1, measured size | v2, estimated |
|---|---:|---:|
| proof | 115,024 B | 140,000 to 165,000 B |
| calldata at 16 gas per byte | 1.84M gas | 2.2M to 2.6M gas |
| calldata at the EIP-7623 floor, 40 per byte | 4.60M gas | 5.6M to 6.6M gas |

On-chain verification of v1 is measured. `nox/vyper` verifies the three
attestation proofs v4 pins: [`NoxV4Verifier`](../../nox/vyper/src/NoxV4Verifier.vy#L54 "verify") with
[`NoxV4Openings`](../../nox/vyper/src/NoxV4Openings.vy#L28 "check"), 19,732 and
10,644 bytes. It costs 14,304,961 gas for the 115,024-byte proof with
calldata excluded, measured with empty access sets (review G1). Of that, about 4.0M is the Merkle openings, 4.3M the FRI
folds, 2.5M DEEP, 1.4M the composition and 1.8M decoding. Fp4 adds field
arithmetic to the DEEP, fold and composition checks, measured once the v2
prover exists. v4
`verify.md` in the STARKs `docs` directory (section 5 at that commit) describes a pool verifier that
pins a v4 statement image; its source is in neither repository this work can
read, so its existence is not assumed here, and the Vyper verifier is
measured on its own.

**The Solidity Poseidon hasher.** A verifier of v4 or v2 needs no Poseidon:
commitments and the transcript are keccak256, the periodic root is pinned,
and the public words are given, not hashed. Poseidon is needed on chain only
where a contract itself computes an in-circuit commitment, such as inserting
a machine leaf into a Poseidon membership tree the bond keeps. A naive
Vyper Goldilocks Poseidon permutation measured 777k gas here, so a depth-16
insertion would cost several million gas. The NOX design will choose between
an on-chain insertion (once per machine), a STARK-proven batch insertion, or
a tree whose leaves a statement proves under a keccak root.
