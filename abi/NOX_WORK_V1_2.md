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

## Jury forfeits and appeal

A verdict no longer reaches its client at `resolve`. It waits
`APPEAL_WINDOW` (2 days) and reaches it on `finalize`, or when an appeal
panel resolves. `onVerdict` keeps its form. A failed panel is still
reported at once. Additions:

    NoxMachineBond:
    forfeit(bytes32[] losers, uint256 each, address[] winners) -> uint256   jury only
    nox() -> address
    event Forfeited(bytes32 indexed machineId, uint256 amount)

    NoxJury:
    APPEAL_WINDOW() -> uint64                       constant, 172800
    APPEAL_SEATS() -> uint256                       constant, 5
    appeal(bytes32 juryId) -> bytes32 appealId      pulls APPEAL_SEATS * seatLock
    finalize(bytes32 juryId)
    withdrawCredit(address to)
    decisionOf(bytes32 juryId) -> Decision
    appealOf(bytes32 appealId) -> bytes32 juryId
    credit(address) -> uint256
    held() -> uint256
    totalCredit() -> uint256
    nox() -> address
    event Decided(bytes32 indexed juryId, uint256 outcome, uint64 appealEnd)
    event Appealed(bytes32 indexed juryId, bytes32 indexed appealId,
                   address appellant, uint256 deposit)
    event VerdictFinal(bytes32 indexed juryId, uint256 outcome, bool reversed)
    event SeatsForfeited(bytes32 indexed juryId, bytes32[] jurors, uint256 taken)
    error NothingToWithdraw()

    struct Decision { uint8 state; uint64 appealEnd; address appellant;
                      uint256 outcome; uint256 deposit; bytes32 appealId;
                      address[] winners }
    Decision state: 0 none, 1 appealable, 2 appealed, 3 final.

The id of an appeal panel is `Ids.jury(jury, subjectKind, subjectId, 2)`; its
`clientOf` is zero, and `appealOf` names the panel it re-judges. The jury
now holds NOX, so a deployment makes it fee exempt like the other
contracts.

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
    postSealed(bytes32 vaultCommit, uint256 reward, uint64 commitEnd, uint64 revealEnd) -> bountyId
    setSealKey(bytes32 machineId, bytes32 x25519Key)   [the operator of the machine]
    seal(bytes32 bountyId, bytes32 panelId, bytes[5] wraps)   [the poster]
    sealKey(bytes32 machineId) -> bytes32
    sealOf(bytes32 panelId) -> bytes32                 keccak256(abi.encode(wraps))
    SEAL_FAILED_BIT() -> 7;  WRAP_LEN() -> 80
    event SealKeySet(bytes32 indexed machineId, bytes32 key)
    event Sealed(bytes32 indexed bountyId, bytes32 indexed panelId,
                 bytes32[5] jurors, bytes32[5] keys, bytes[5] wraps)
    event Defaulted(bytes32 indexed bountyId, uint8 paidClaims)
    Bounty gains: bool sealedTests, bytes32 juryId

A wrap: eph_pk[32] | ChaCha20-Poly1305(vaultKey), key keccak256(
"NONOS.nox.vault.wrap.v1" | X25519 shared | eph_pk | juror_pk), nonce 0,
AD bountyId | panelId (PROOF-BOUNTY.md, sealed tests).

    bountyId = keccak256(abi.encode(PROOF_BOUNTY_TAG, chainId, contract, poster, nonce))
    commit   = keccak256(abi.encode(PROOF_COMMIT_TAG, bountyId, machineId, proofHash, salt))
    PROOF_BOUNTY_TAG = keccak256("NONOS.nox.proof.bounty.v1")
    PROOF_COMMIT_TAG = keccak256("NONOS.nox.proof.commit.v1")

The full ABI is `nox/package/abi/NoxProofBounty.json`.

## What the OS calls

`nonos_nox_config` names the two clients as contracts of their own,
`ReleaseRegistry` and `ProofBounty`. The devnet (`tools/devnet.sh`) puts
them at the deployer fourth and fifth nonces,
`0xcf7ed3acca5a467e9e704c703e8d87f634fb0fc9` and
`0xdc64a140aa3e981100a9beca4e685f962f0cf6c9`; mainnet and Sepolia have
neither until the deployer deploys. The wallet INTENT kinds
(`settle_proto/src/kinds.rs`) gain:

    30  ReleaseRegistry  publish, attest, challenge, releaseLock, withdrawCredit
    31  ProofBounty      post, postSealed, commit, reveal, judge, setSealKey,
                         seal, withdrawCredit
    29  Jury             gains appeal, finalize, withdrawCredit
    28  NoxMachineBond   gains warm

Settle start-up check now holds the jury and both clients to the same
fee-exempt, not-blacklisted test as the settlement and the bond, since
each holds NOX.
