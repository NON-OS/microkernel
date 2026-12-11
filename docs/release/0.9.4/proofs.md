# 0.9.4 rows: proofs

Every proof is a transparent STARK and every claimed bit is proven. Each
bound names its source: the FRI bound of BCIKS20 at the Johnson radius, and
Fiat-Shamir with Keccak as a random oracle. No bit rests on the
up-to-capacity conjecture.

A pin is one commit of NON-OS/STARKs: the parameters, the circuits and
every verifier built from them. Each row below holds for the pin a release
ships.

| Row | Gate | Area | Status |
|---|---|---|---|
| PF-1 | the shielded pool at tree depth 26: one direct transfer at the proven bits of the pin, its whole-transaction gas measured, a wasm prover whose proof bytes equal the native ones, cover notes on by default, and the liveness test (`contracts/test/test_liveness.py`) passing | release | open |
| PF-2 | every verifier of the pin (Rust, wasm, Vyper and Yul) accepts and refuses the same proofs, shown by one cross-test over the pinned vectors and their forgeries (NON-OS/STARKs `6f53d3d`). Lean is the source of the parameters and the proven bits, not a verifier: the pin carries the set Lean sums its bits for, or CI fails (`Shield.T1.the_constants_are_the_set`, `t1lab/tests/lean_set.rs`, NON-OS/STARKs `49f6ed7`) | release | open |
| PF-3 | the red team (bit flips, forgery families, the chain run and the fuzzer) runs in CI on every pin change, with 0 forgeries accepted | release | open |
| PF-4 | each pin publishes its gas, prove time and peak memory, each with the machine it was measured on and the command that measured it. Pin f07d003: one verify 2,256,628 gas; the wallet transfer proves in 0.456 s at 4 threads and 1.236 s at one, 214 MiB peak, on a 4-core x86_64 host ([pin-cost.md](pin-cost.md)). Passes when the pool transfer and a browser proof are measured the same way | release | open |
| PF-5 | the release seal enrols exactly the shipped capsules: a transcript slot without a committed trailer and manifest, or a shipped capsule without a slot, stops the seal. Today the capsule transcript has 168 slots and 167 trailers; slot 49 has neither trailer nor manifest | release | open |
| PF-6 | every enrolled slot is enrolled and checked from cold within the measured budget. A capsule slot is a native path and proves nothing: 170 slots enrol in 0.07 s and verify in 0.04 s; the kernel and loader slots carry a format 8 proof, 193 ms and a peak of 6,720 KiB each, verified in 28 ms (`nonos-stark-enroll` on a 4-core x86_64 host, 10 December 2026; [README](../../../nonos-stark-enroll/README.md)). Passes on the release image with its own figures | release | open |

## Sources

- T1 at rate 2^-7 and 23 queries: 100.24 proven bits, proof 55,594 B,
  NON-OS/STARKs `04dacbb`; the sum of the bits is checked in Lean
  (`Shield.T1.t1_summed_bits`).
- Depth 26 is approved as the next pin; until it is pinned, the pool runs
  the depth of the current pin.
