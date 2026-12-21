# OS features: proof anchors and bounties

Features 8 and 9 of [OS features and their contracts](os-features.md): proof anchors and proof bounties.

## 8. Proof anchors

| | |
|---|---|
| Purpose | Record that a 32-byte hash existed by a given block, under a kind and a scope: a release proof anchors. |
| Called by | Kind 8, one kind-1 anchor per `proof_anchors` word of a schema 3 release, scoped to the listing id (`capsule_wallet_nonos/src/wallet/intent/entry_release.rs`); view 50 `anchoredAt(bytes32,uint8,bytes32)` read back by `landed.rs`. |
| Contract | `NoxProofAnchor.vy`: `anchor(bytes32,uint8,bytes32)` 0x5c4993f7 ([anchor](../../nox/vyper/src/NoxProofAnchor.vy#L34 "anchor")), `anchoredAt(bytes32,uint8,bytes32)` 0xc4aea52d returning the block number as `uint64` ([anchoredAt](../../nox/vyper/src/NoxProofAnchor.vy#L53 "anchoredAt")); event `Anchored(bytes32,uint8,bytes32,address)` with the anchor, kind and scope indexed and the sender as data ([Anchored](../../nox/vyper/src/NoxProofAnchor.vy#L23 "Anchored")). |
| NOX flows | None. |
| Trust | Anyone may anchor. The first anchoring of a triple is kept; a later one is not refused and changes nothing ([anchor body](../../nox/vyper/src/NoxProofAnchor.vy#L45 "anchors")), so a wallet that sends a repeated `proof_anchors` word or resends an anchor still lands. An anchor proves the hash existed by that block, not who made it. |

No admin, no upgrade. Fixed at deployment: nothing. Constant:
`RELEASE_PROOF`, kind 1, the only kind ([RELEASE_PROOF](../../nox/vyper/src/NoxProofAnchor.vy#L19 "RELEASE_PROOF")); any other kind and a zero anchor
are refused ([the asserts](../../nox/vyper/src/NoxProofAnchor.vy#L43 "zero anchor")), and a further kind is a new deployment. Deployed by
`nox/vyper/tools/deploy_plan.py` after the listing registry and before the TPM challenge, the last of its thirteen ([ORDER](../../nox/vyper/tools/deploy_plan.py#L79 "NoxProofAnchor")).

## 9. Proof bounties

| | |
|---|---|
| Purpose | A reward for a proof of a sealed Lean statement, or for passing tests sealed to the drawn jurors, paid only to work a jury of bonded machines finds passes. |
| Called by | Kind 31 (`nonos_nox_work/src/v12_calls.rs`, `sealed.rs`); the `Posted` of the feed, `Won` and `Unmet` (`settle_proto/src/market/proof.rs`). |
| Contract | `NoxProofBounty.vy`: `proof_state.vy`, `proof_claims.vy`, `proof_judging.vy`, `proof_seal.vy`, with `nox_flow.vy`. A client of `NoxMachineBond` and `NoxJury`, named by both at their construction. |
| NOX flows | `post` ([post](../../nox/vyper/src/proof_claims.vy#L76 "post")) and `postSealed` ([postSealed](../../nox/vyper/src/proof_claims.vy#L95 "postSealed")) pull the reward and the jury fee whole. Each claim locks one seat lock of the bond of the claiming machine until the bounty closes. With nothing revealed, `judge` ([judge](../../nox/vyper/src/proof_judging.vy#L57 "judge")) credits the poster both. Otherwise the verdict of the jury credits the jury fee to the owners of the majority jurors, remainder burned, and the reward to the owner of the earliest passing revealed claim, or back to the poster when none passes; a failed jury returns both. A sealed-tests bounty whose first panel the poster never sealed, or whose verdict says the seal did not open, shares the reward among the owners of the revealed claimants. No fee is taken and a failed proof is not slashed. Every payout is a credit withdrawn by `withdrawCredit` ([withdrawCredit](../../nox/vyper/src/NoxProofBounty.vy#L72 "withdrawCredit")). |
| Trust | The majority of the drawn jurors runs the check honestly; a juror that leaks sealed tests is not caught on chain. |

Fixed at deployment: bond, jury, jury fee. The Vyper port has no
timelock, guardian, pause or `setJuryFee` of the Solidity reference
(`nox/package/contracts/src/NoxProofBounty.sol`, a test reference for the
differential fuzz that is never deployed); its money is
`formal/Formal/Nox/Bounty*.lean` (P8, P14 and P15 of `PROOF-BOUNTY.md`,
every closing paying exactly reward and fee, a default paying only
claimants and jurors, the rest burned), and
`nox/vyper/tests/test_differential_bounty.py` compares it with the
reference on fuzzed bounties.
