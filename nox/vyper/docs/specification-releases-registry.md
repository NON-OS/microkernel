# Releases and anchors: NoxReleaseRegistry

This page specifies `NoxReleaseRegistry`.

## NoxReleaseRegistry

Purpose: release digests anchored on chain and attested by bonded machines
that rebuilt them. The bond asks it whether a release counts.

State: anchors (publisher, source hash, recipe digest, claimed digest,
time), claims keyed by `keccak256(abi_encode(anchorId, digest))` (state,
attesters, challenger, fee, stake, jury), attestations per anchor and
machine, the latest window end per claim, `held`, `credit`,
`totalCredit`. Immutables: bond, jury, `juryFee`, `stake`.
Claim states: unclaimed, open, challenged, refuted, upheld.

| Function | Caller | Effect |
|---|---|---|
| `publish(sourceHash, recipeDigest, digest) -> bytes32` | anyone | Anchors a source and recipe with the digest the caller claims. |
| `attest(anchorId, machineId, digest)` | machine operator | Records a rebuild to `digest`, once per machine and anchor, at most 9 attesters per claim, while the claim is open or upheld; locks one seat lock of bond for 7 days. |
| `releaseLock(anchorId, machineId)` | anyone | After the 7 days, unless the claim is challenged, unlocks the bond of the attester. |
| `challenge(anchorId, digest) -> bytes32` | anyone | For an open claim with attesters, pulls `juryFee + stake` and opens a jury excluding the attesters, on the subject `keccak256(abi_encode(claimId, n))` for its n-th challenge (at most 2^32), so a claim whose jury failed can be challenged again; one jury at a time per claim. |
| `onVerdict(juryId, outcome, failed, winners)` | jury | Applies the verdict, below. |
| `withdrawCredit(to)` | credit holder | Sends all of the credit of the caller. |

`reproduced(anchorId, digest)` is true when the claim is upheld, or open
with at least 3 attesters and every attestation window passed, or
challenged after it met those two (a challenge alone never stops the
machines on a release). A verdict that the digest reproduces upholds the
claim; one that it does not refutes it, and every attester with bond left
is slashed for the challenger. A failed jury reopens the claim, returns
the stake and burns the jury fee. The table in `economics.md` gives where the
fee and stake go.

Views: `reproduced`, `claimOf`, `challenges` (challenges opened per
claim), and the getters of the state above.

Events: `Anchored`, `Attested`, `LockReleased`, `Challenged`, `Upheld`,
`Refuted`, `ChallengeFailed`, `AttesterSlashed`, `AttesterGone`,
`Credited`, `CreditWithdrawn`.

Reverts: `"not paired"`, `"zero address"`, `"zero digest"`, `"already
anchored"`, `"unknown anchor"`, `"not operator"`, `"already attested"`,
`"wrong claim state"`, `"too few machines"` (`challenge`; review J2),
`"too many attesters"`, `"not attested"`,
`"already released"`, `"still locked"`, `"no attesters"`, `"not jury"`,
`"unknown jury"`, `"nothing to withdraw"`, and `nox_flow` reasons.

| Constant | Value |
|---|---|
| attestation window | 7 days |
| quorum | 3 attesters |
| attesters per claim | 9 |
| jury subject kind | 4 (the settlement uses 1 to 3) |
