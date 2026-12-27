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
| PF-1 | the shielded pool at tree depth 26: one direct transfer at the proven bits of the pin, its whole-transaction gas measured, a wasm prover whose proof bytes equal the native ones, cover notes on by default, and the liveness test (`contracts/test/test_liveness.py`) passing. At pool `cbbec04` (the T2 set, 141.4 proven bits, a second DEEP coefficient for each column at gz): the whole transfer costs 3,512,711 gas, a withdrawal 3,826,636, each equal on anvil in the gas record of that commit ([pin-cost.md](pin-cost.md)). At pool `80b986d` and pin d3997a7: the liveness test passes (2 of 2); the wasm prover makes both pinned proofs equal byte for byte to the native ones (`nox_prove_wasm/js/check.mjs`); the wasm prover is not yet at T2; the wallet core plan names cover notes and by default (`Speed::Private`) never spends a note in the transfer that inserts it. The pool is on Ethereum mainnet at `0xaFd32F7b0E40844257853473602F8Cb6570E21E2`, its first deployment transaction in block 26,627,829 (the deployment record of NON-OS/shielded-pool), and the wallet names it there ([`userland/capsule_wallet_nonos/src/wallet/chain_nets.rs`](../../../userland/capsule_wallet_nonos/src/wallet/chain_nets.rs)). Passes when the NØNOS wallet makes one transfer on the booted release image | release | open |
| PF-2 | every verifier of the pin (Rust, wasm, Vyper and Yul) accepts and refuses the same proofs, shown by one cross-test over the pinned vectors and their forgeries (NON-OS/STARKs `6f53d3d`). Lean is the source of the parameters and the proven bits, not a verifier: the pin carries the set Lean sums its bits for, or CI fails (`Shield.T1.the_constants_are_the_set`, `t1lab/tests/lean_set.rs`, NON-OS/STARKs `49f6ed7`). At d3997a7, `tools/starks-redteam` runs this cross-test on every pin change: `ci/cross_verify.py` gives 73 cases for `spec/t1` and 73 for `spec/t1-user`, each accepted or refused alike by all four verifiers, and `t1lab/tests/lean_set.rs` passes. Passes when a pin change lands through it | release | open |
| PF-3 | the red team (bit flips, forgery families, the chain run and the fuzzer) runs in CI on every pin change, with 0 forgeries accepted. A unit that moves the `starks` input of `flake.lock` runs `tools/starks-redteam` in [`nonos-ci/local-checks.sh`](../../../nonos-ci/local-checks.sh): the source held to the narHash, every bit flip of the pinned proof, the families, the verifier fuzz (Rust and chain entry) and 1,000 forged transactions a proof on anvil. At d3997a7: 413,008 flips, 4,030 fuzz cases and 2,000 transactions, 0 accepted, in 11.7 minutes with the cross-test and its builds on a 4-core x86_64 host. Passes when a pin change lands through it | release | open |
| PF-4 | each pin publishes its gas, prove time and peak memory, each with the machine it was measured on and the command that measured it. Pin d3997a7: one verify 2,256,628 gas; the wallet transfer proves in 0.456 s at 4 threads and 1.236 s at one, 214 MiB peak, on a 4-core x86_64 host ([pin-cost.md](pin-cost.md)). A private transfer through the pool costs 3,512,711 gas and a withdrawal 3,826,636 (pool `cbbec04`, [pin-cost-pool.md](pin-cost-pool.md)); a browser proves in 2.041 s on four workers and in 4.89 to 5.71 s on one thread with SIMD128. Passes when a phone is measured the same way | release | open |
| PF-5 | the release seal enrols exactly the shipped capsules: a transcript slot without a committed trailer and manifest, or a shipped capsule without a slot, stops the seal. Today the capsule transcript has 168 slots and 167 trailers; slot 49 has neither trailer nor manifest | release | open |
| PF-6 | every enrolled slot is enrolled and checked from cold within the measured budget. A capsule slot is a native path and proves nothing: 170 slots enrol in 0.07 s and verify in 0.04 s; the kernel and loader slots carry a format 8 proof (pin d3997a7; the gates also accept format 7, row SC-9), 193 ms and a peak of 6,720 KiB each, verified in 28 ms (`nonos-stark-enroll` on a 4-core x86_64 host, 10 December 2026; [README](../../../nonos-stark-enroll/README.md)). Passes on the release image with its own figures | release | open |

## Sources

- T1 at rate 2^-7 and 23 queries: 100.24 proven bits, proof 55,594 B,
  NON-OS/STARKs `04dacbb`; the sum of the bits is checked in Lean
  (`Shield.T1.t1_summed_bits`).
- Depth 26 is approved as the next pin; until it is pinned, the pool runs
  the depth of the current pin.
