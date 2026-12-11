# NOX work payment ABI, version 1.2 (additive)

Status: DRAFT. Versions 1 (`abi/NOX_WORK_V1.md`) and 1.1
(`abi/NOX_WORK_V1_1.md`) are unchanged in meaning: every call, event, id
and typed struct they list keeps its form. This page lists what 1.2 adds,
for NoxReleaseRegistry (nox/package/contracts/spec/RELEASE-REGISTRY.md).

## Clients of the bond and the jury

NoxMachineBond and NoxJury each take a list of client contracts at
construction, fixed for their lifetime:

    NoxMachineBond(nox, treasury, settlement, jury, address[] clients,
                   timelock, guardian, minBond, cap)
    NoxJury(bond, settlement, address[] clients)
    isClient(address) -> bool                      [both]
    clientOf(bytes32 juryId) -> address            [NoxJury]

A client may call the bond `lock`, `unlock` and `slashFor`, as the
settlement and the jury may. A client may `open` a jury panel; the jury
reports that the verdict of the panel to the client that opened it, through
`onVerdict`. Every jury client must also be a bond client. These are
constructor changes only: no selector of 1 or 1.1 changes.

Subject kinds: 1 bounty, 2 escrowed order, 3 score (the settlement), 4
release claim (the registry), 5 proof bounty (NoxProofBounty).

## Bond warm-up

New bond, from `register` or `topUpBond`, enters the draw only after
`WARMUP` (7 days). Until then it shares slashes and the jury pool but
weighs nothing in the draw, so a bond borrowed for one block cannot buy a
jury seat. Additions:

    WARMUP() -> uint64                              constant, 604800
    warming(bytes32 machineId) -> uint256
    warmAt(bytes32 machineId) -> uint64
    warm(bytes32 machineId)                         anyone, once now >= warmAt
    event Warming(bytes32 indexed machineId, uint256 warming, uint64 warmAt)
    event Warmed(bytes32 indexed machineId, uint256 amount)
    error NothingWarming(bytes32 machineId)
    error NotWarm(uint64 warmAt)

`drawWeight()` is now the warmed bond only. `totalActiveBond()` is
unchanged in meaning. No selector of 1 or 1.1 changes.

## NoxReleaseRegistry

    publish(bytes32 sourceHash, bytes32 recipeDigest, bytes32 digest) -> anchorId
    attest(bytes32 anchorId, bytes32 machineId, bytes32 digest)
    releaseLock(bytes32 anchorId, bytes32 machineId)
    challenge(bytes32 anchorId, bytes32 digest) -> juryId
    onVerdict(bytes32 juryId, uint256 outcome, bool failed, address[] winners)
    withdrawCredit(address to)
    setFees(uint256 juryFee, uint256 stake)            [timelock]
    reproduced(bytes32 anchorId, bytes32 digest) -> bool

    anchorId = keccak256(abi.encode(ANCHOR_TAG, chainId, registry, publisher,
                                    sourceHash, recipeDigest))
    claimId  = keccak256(abi.encode(anchorId, digest))
    ANCHOR_TAG = keccak256("NONOS.nox.anchor.v1")

The full ABI is `nox/package/abi/NoxReleaseRegistry.json`.

## NoxProofBounty

    post(bytes32 statement, uint256 reward, uint64 commitEnd, uint64 revealEnd) -> bountyId
    commit(bytes32 bountyId, bytes32 machineId, bytes32 commit)
    reveal(bytes32 bountyId, bytes32 machineId, bytes32 proofHash, bytes32 salt)
    judge(bytes32 bountyId) -> juryId
    onVerdict(bytes32 juryId, uint256 outcome, bool failed, address[] winners)
    withdrawCredit(address to)
    setJuryFee(uint256 juryFee)                        [timelock]

    bountyId = keccak256(abi.encode(PROOF_BOUNTY_TAG, chainId, contract, poster, nonce))
    commit   = keccak256(abi.encode(PROOF_COMMIT_TAG, bountyId, machineId, proofHash, salt))
    PROOF_BOUNTY_TAG = keccak256("NONOS.nox.proof.bounty.v1")
    PROOF_COMMIT_TAG = keccak256("NONOS.nox.proof.commit.v1")

The full ABI is `nox/package/abi/NoxProofBounty.json`.
