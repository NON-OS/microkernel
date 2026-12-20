# NOX work contracts: NoxMachineBond

This page covers the calls, views, events and structs of the machine bond
contract.

## NoxMachineBond

    register(Registration r, Posture posture, bytes quote, bytes32 sigR,
             bytes32 sigS, uint256 amount)
             -> bytes32 machineId                                   0x138bf8b3
    reattest(bytes32 machineId, bytes32 image, bytes32 anchorId,
             uint64 refBlock, Posture posture, bytes quote, bytes32 sigR,
             bytes32 sigS)                          [operator]      0x12228a9f
    topUpBond(bytes32 machineId, uint256 amount)                    0x0b92c1a7
    warm(bytes32 machineId)                                         0xaafcbb76
    requestExit(bytes32 machineId)                  [owner]         0x34980aaa
    withdrawBond(bytes32 machineId)    [owner, EXIT_DELAY after exit] 0x7285e1ac
    claimRewards(bytes32 machineId)                                 0x7790ddc6
    withdrawCredit(address to)                                      0x6c8cc9d9
    proveEquivocation(Statement a, bytes sigA, Statement b, bytes sigB) 0xc953dce6
    proveContradiction(Statement s, bytes sig)                      0x6422d9d0
    lock(bytes32 machineId, uint256 amount)  [settlement, jury, client] 0xb3b77a51
    unlock(bytes32 machineId, uint256 amount) [settlement, jury, client] 0xb0768d1e
    slashFor(bytes32 machineId, address prover) -> uint256
                                             [settlement, client]   0x2c20fdb8
    forfeit(bytes32[] losers, uint256 each, address[] winners) -> uint256
                                                     [jury]         0xfb374f6a

New bond, from `register` or `topUpBond`, is warming: it enters the jury
draw only through `warm`, once `warmAt(machineId)` has passed.
`withdrawBond` credits the bond to the owner; `withdrawCredit` sends it.
`claimRewards` credits a machine share of other machines' slashes to its
owner.

Views: `machineOf(bytes32) -> Machine` 0x41819157, `isActive(bytes32)`
0x5c36901c (active, and its latest attested release still counts),
`machineIdOf(bytes32 ekHash)` 0x895fdc90 (the id that key registers under now),
`freeBond(bytes32)`, `ownerOf(bytes32)`, `operatorOf(bytes32)`,
`attestedRelease(bytes32,uint32)`, `anchorOf(bytes32,uint32)`,
`warming(bytes32)`, `warmAt(bytes32)`, `pendingRewards(bytes32)`,
`verifyStatement(Statement,bytes)`, `seatLock()` (minBond / 10),
`drawWeight()`, `sample(uint256)`, `isClient(address)`, `credit(address)`,
`totalCredit()`, `totalBonded()`, `totalActiveBond()`,
`accRewardPerBond()`, `undistributed()`, `reserved()`, `solvent()`,
`minBond()`, `genesisReleases(uint256)`, `nox()`, `settlement()`, `jury()`,
`registry()`, `quoteCheck()`,
`eip712Domain()` 0x84b0196e (EIP-5267: fields 0x0f, "NONOS Bond", "1", the
chain id, the bond, a zero salt, no extensions).

Events:

    Registered(bytes32 indexed machineId, address indexed operator,
               address indexed owner, bytes32 release, uint256 bond)
    PostureAttested(bytes32 indexed machineId, uint32 attestation,
                    bytes32 registryRoot, uint8 dmaVendor, bool dmaEnforcing,
                    uint32 unconfinedGrants, uint32 identityDevices)
    Reattested(bytes32 indexed machineId, uint32 attestation, bytes32 release)
    BondChanged(bytes32 indexed machineId, uint256 bond, uint256 locked)
    ExitRequested(bytes32 indexed machineId, uint64 exitAt)
    BondWithdrawn(bytes32 indexed machineId, address indexed owner,
                  uint256 amount)
    Slashed(bytes32 indexed machineId, uint8 reason, address indexed prover,
            uint256 amount)
    Forfeited(bytes32 indexed machineId, uint256 amount)
    Burned(uint256 amount)
    CreditWithdrawn(address indexed account, address indexed to,
                    uint256 amount)

`Slashed.reason` is not indexed: 1 equivocation, 2 contradiction, 3 a
the slash of client.

Structs:

    Registration { bytes32 ekHash; bytes32 akX; bytes32 akY; address operator;
                   address owner; bytes32 image; bytes32 anchorId;
                   uint64 refBlock; }
    Posture      { bytes32 registryRoot; bytes32 releaseSet; uint8 dmaVendor;
                   bool dmaEnforcing; uint32 unconfinedGrants;
                   uint32 identityDevices; }
    Statement    { bytes32 machineId; uint8 kind; bytes32 subject; uint64 seq;
                   bytes32 body; bytes32 release; uint32 attestation; }
    Machine      { address operator; uint32 slot; uint32 attestations;
                   uint8 status; uint64 exitAt; address owner; bytes32 akX;
                   bytes32 akY; bytes32 release; uint256 bond; uint256 locked;
                   uint256 rewardDebt; }

Machine status: 0 unregistered, 1 active, 2 exiting, 3 closed, 4 slashed.
