# Internal reviews of the NOX set

Internal reviews of the contracts at private revision `ebb52b99e3`.
See [audit scope](../audit-scope.md) for the scope of an independent audit.

| Contract | Review | High | Medium | Low |
|---|---|---:|---:|---:|
| NoxV4Openings, NoxV4Verifier | [NoxV4Verifier.md](NoxV4Verifier.md) | 0 | 0 | 0 |
| NoxQuoteCheck | [NoxQuoteCheck.md](NoxQuoteCheck.md) | 0 | 0 | 1 |
| NoxMachineBond | [NoxMachineBond.md](NoxMachineBond.md) | 0 | 2 | 0 |
| NoxWorkSettlement | [NoxWorkSettlement.md](NoxWorkSettlement.md) | 0 | 1 | 2 |
| NoxJury | [NoxJury.md](NoxJury.md) | 0 | 2 | 0 |
| NoxReleaseRegistry | [NoxReleaseRegistry.md](NoxReleaseRegistry.md) | 0 | 1 | 0 |
| NoxProofBounty | [NoxProofBounty.md](NoxProofBounty.md) | 0 | 0 | 1 |
| NoxDepositForwarder, NoxChunkEscrow | [NoxChunkEscrow.md](NoxChunkEscrow.md) | 0 | 0 | 4 |
| NoxListingRegistry | [NoxListingRegistry.md](NoxListingRegistry.md) | 0 | 0 | 1 |
| NoxProofAnchor | [NoxProofAnchor.md](NoxProofAnchor.md) | 0 | 0 | 0 |

## Open before deployment

| Finding | What | Needs |
|---|---|---|
| NoxJury J1, NoxMachineBond B2 | an exit removes draw weight after the seed is public, so seats can be steered | a contract change: removed weight cools past the draw window |
| NoxMachineBond B1 | the quote binds the operator but not the owner, so a registration can be taken and the TPM shut out for good | a contract change: bind the owner, or accept `register` only from the operator |
| NoxReleaseRegistry R1 | repeated challenges keep a release suspended while juries fail | a contract change: a claim stays reproduced until refuted, and a failed jury keeps the fee |
| NoxJury J2, NoxWorkSettlement W4 | a draw that cannot seat five fails, and a failed order jury refunds the buyer | a stated minimum of eligible machines |
| NoxV4Verifier | the composition, DEEP and FRI arithmetic not re-derived in this pass | the independent audit |
