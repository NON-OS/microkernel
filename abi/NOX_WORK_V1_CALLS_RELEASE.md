# NOX work contracts: NoxReleaseRegistry and NoxTpmChallenge

This page covers the calls, views, events and structs of the release
registry and the TPM challenge contracts.

## NoxReleaseRegistry

    publish(bytes32 sourceHash, bytes32 recipeDigest, bytes32 digest)
            -> bytes32 anchorId                                     0x155c4a4e
    attest(bytes32 anchorId, bytes32 machineId, bytes32 digest)
                                                    [operator]      0x83c30871
    releaseLock(bytes32 anchorId, bytes32 machineId)                0xbec98858
    challenge(bytes32 anchorId, bytes32 digest) -> bytes32 juryId   0xada3a764
    onVerdict(bytes32 juryId, uint256 outcome, bool failed,
              address[] winners)                    [jury]          0x9d96e0df
    withdrawCredit(address to)                                      0x6c8cc9d9

An attestation locks one seat lock of the bond of the machine for seven days. A
digest counts (`reproduced(anchorId, digest)`) when a jury upheld it, or
when its claim is open with at least three attesters and every attestation
window has passed. A claim holds at most nine attesters. A challenge pulls
the jury fee and the stake; if the digest reproduces, the stake is split
among the attesters' owners; if not, the stake returns to the challenger
and every attester still bonded is slashed for the challenger.

Views: `reproduced(bytes32,bytes32)` 0x001588bf, `anchors(bytes32) ->
Anchor`, `attestations(bytes32,bytes32) -> Attestation`, `claimOf(bytes32)
-> Claim`, `claimOfJury(bytes32)`, `windowEnd(bytes32)`, `credit(address)`,
`held()`, `totalCredit()`, `juryFee()`, `stake()`, `bond()`, `jury()`.

Events:

    Anchored(bytes32 indexed anchorId, address indexed publisher,
             bytes32 sourceHash, bytes32 recipeDigest, bytes32 digest)
    Attested(bytes32 indexed anchorId, bytes32 indexed machineId,
             bytes32 digest, uint64 until)
    LockReleased(bytes32 indexed anchorId, bytes32 indexed machineId)
    Challenged(bytes32 indexed claimId, address indexed challenger,
               bytes32 juryId)
    ChallengeFailed(bytes32 indexed claimId)
    Upheld(bytes32 indexed claimId)
    Refuted(bytes32 indexed claimId)
    AttesterSlashed(bytes32 indexed claimId, bytes32 indexed machineId,
                    uint256 amount)
    AttesterGone(bytes32 indexed claimId, bytes32 indexed machineId)
    Credited(address indexed account, uint256 amount)
    FeeBurned(bytes32 indexed claimId, uint256 amount)
    RemainderBurned(bytes32 indexed claimId, uint256 amount)
    CreditWithdrawn(address indexed account, address indexed to,
                    uint256 amount)

Structs:

    Anchor      { address publisher; bytes32 sourceHash; bytes32 recipeDigest;
                  bytes32 digest; uint64 publishedAt; }
    Claim       { bytes32 anchorId; bytes32 digest; uint8 state;
                  address challenger; uint256 fee; uint256 stake;
                  bytes32 juryId; bytes32[] attesters; }
    Attestation { bytes32 digest; uint64 until; uint256 lock; bool released; }

Claim state: 0 unclaimed, 1 open, 2 challenged, 3 refuted, 4 upheld.

## NoxTpmChallenge

    challenge(bytes32 machineId) -> bytes32 juryId                 0xcffd46dc
    audit() -> bytes32 juryId                                      0x1ddc0ef0
    audit(bytes header) -> bytes32 juryId                          0xec01413d
    onVerdict(bytes32 juryId, uint256 outcome, bool failed,
              address[] winners)                    [jury]          0x9d96e0df
    withdrawCredit(address to)                                      0x6c8cc9d9
    challengeOf(bytes32 machineId) -> Challenge                     0xee9e9c4b
    challengeCount(bytes32 machineId) -> uint256                    0x0063d039

    Challenge   { address challenger; uint256 fee; bytes32 juryId; }

Verdict bit 0 (GENUINE) clears the machine; clear, the machine is slashed,
half its bond to the challenger.
