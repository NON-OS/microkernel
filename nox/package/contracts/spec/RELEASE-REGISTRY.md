# NoxReleaseRegistry

Release digests anchored on chain, and bonded machines attesting that
they rebuilt a release to a digest. An attester whose digest a jury finds
does not reproduce is slashed. Source: `nox/package/contracts/src/NoxReleaseRegistry.sol` and
`src/registry/`. It is a client of NoxMachineBond and NoxJury, fixed in
both at construction. Its invariants (R1 to R17) are in
[INVARIANTS.md](INVARIANTS.md).

## Flow

1. `publish(sourceHash, recipeDigest, digest)`: anyone; `digest` not zero.
   `anchorId = keccak256(ANCHOR_TAG, chainid, registry, publisher,
   sourceHash, recipeDigest)`, so one publisher anchors one source and
   recipe once. The digest of the publisher carries no weight by itself.
2. `attest(anchorId, machineId, digest)`: the operator of the machine, once per
   machine per anchor, for a non-zero digest whose claim is new, open or
   upheld, with fewer than `MAX_ATTESTERS` (9) attesters. It locks
   `seatLock` in the bond for `WINDOW` (7 days).
3. `reproduced(anchorId, digest)` is true once a jury upheld the digest, or
   while its claim is open with at least `QUORUM` (3) attesters and every
   the window of the attester has passed.
4. `challenge(anchorId, digest)`: anyone, on an open claim with at least
   one attester. `juryFee + stake` is pulled whole, and a jury of subject
   kind 4, excluding every attester, judges bit 0, "the release rebuilds to
   this digest".
5. Verdict: the jury fee is split equally among the winning jurors,
   remainder to the treasury.
   - Upheld: the stake is split equally among the attesters' owners,
     remainder to the treasury. An upheld claim cannot be challenged again.
   - Refuted: the stake returns to the challenger and every attester is
     slashed through `slashFor` with the challenger as prover. An attester
     already slashed is named in `AttesterGone` and does not stop the
     verdict. A refuted claim takes no further attestation.
   - Failed jury: fee and stake return to the challenger and the claim is
     open again.
6. `releaseLock(anchorId, machineId)`: anyone, once the attester window
   has passed and its claim is not under challenge.

## Governance

Constructor: `(nox, bond, jury, treasury, timelock, guardian, juryFee,
stake)`. The timelock sets both with `setFees` and lifts a pause. The
guardian or the timelock pauses `publish`, `attest` and `challenge`; lock
releases, verdicts and withdrawals are never paused. There is no cap on
what it holds.

## Interface

`nox/package/contracts/src/interfaces/INoxReleaseRegistry.sol`; ABI
`nox/package/abi/NoxReleaseRegistry.json`, storage layout
`nox/package/layout/NoxReleaseRegistry.json`, both written by
`nox/package/contracts/tools/export.py`.

The jurors rebuild off chain; a verdict rests on three of five
bond-weighted, randomly drawn machines ([THREAT-MODEL.md](THREAT-MODEL.md),
X4).
