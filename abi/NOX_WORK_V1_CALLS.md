# NOX work contracts: calls, events and structs

The external interface of each work contract in `nox/vyper/src`, as Vyper
0.4.3 compiles it, with each selector. The identifiers, typed data and quote
these calls use are on [NOX_WORK_V1.md](NOX_WORK_V1.md). Every selector and
event below is reproduced by

    vyper -f abi,method_identifiers nox/vyper/src/<Contract>.vy

Tuples are written by their struct names; the structs follow each contract.
Bracketed notes name who may call. A call without one is open to anyone.

## NoxMachineBond

    register(Registration r, Posture posture, bytes quote, bytes32 sigR,
             bytes32 sigS, bytes32[] enrolProof, uint256 amount)
             -> bytes32 machineId                                   0x66ab165a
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
`freeBond(bytes32)`, `ownerOf(bytes32)`, `operatorOf(bytes32)`,
`attestedRelease(bytes32,uint32)`, `anchorOf(bytes32,uint32)`,
`warming(bytes32)`, `warmAt(bytes32)`, `pendingRewards(bytes32)`,
`verifyStatement(Statement,bytes)`, `seatLock()` (minBond / 10),
`drawWeight()`, `sample(uint256)`, `isClient(address)`, `credit(address)`,
`totalCredit()`, `totalBonded()`, `totalActiveBond()`,
`accRewardPerBond()`, `undistributed()`, `reserved()`, `solvent()`,
`minBond()`, `genesisReleases(uint256)`, `nox()`, `treasury()`,
`settlement()`, `jury()`, `registry()`, `quoteCheck()`,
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

## NoxWorkSettlement

Listings and orders:

    list(Listing l, Statement s, bytes sig) -> bytes32 listingId    0xac196dd1
    delist(bytes32 listingId)                       [operator]      0x2d0a85aa
    buy(bytes32 listingId, uint256 maxPrice) -> bytes32 orderId     0x0ddeb632
    buyEscrowed(bytes32 listingId, uint256 maxPrice) -> bytes32     0xbbaedae7
    confirm(bytes32 orderId)                        [buyer]         0x797af627
    collect(bytes32 orderId)          [after the delivery window]   0x497777d5
    contest(bytes32 orderId)          [buyer, within the window]    0x1548fc02
    challengeScore(bytes32 listingId) -> bytes32 juryId             0x2f736b1d

Listing kinds 1 to 4 (the OS reads 1 app, 2 skill pack, 3 model pack,
4 service). Price models: 0 free, 1 paid, 2 per use, 3 escrowed. A listing
`stake`, at least `seatLock()`, is locked in the bond of the machine until it is
delisted and no order or challenge is open against it.

Pay-per-use channels:

    open(address payee, bytes32 listingId, uint256 amount, uint64 expiry,
         address reclaimTo) -> bytes32 channelId                    0x631969a5
    topUp(bytes32 channelId, uint256 amount)                        0xb67644b9
    settle(Voucher[] vouchers, bytes[] sigs)                        0x13508ec8
    close(bytes32 channelId)              [after expiry + GRACE]    0x39c79e0c

A nonzero `listingId` must name an active per-use listing whose payout is
the payee. `settle` takes at most 64 vouchers and skips one at or below the
settled amount.

Bounties:

    post(bytes32 vaultCommit, uint256 reward, uint64 claimEnd,
         uint64 revealEnd) -> bytes32 bountyId                      0x6a4b8032
    claimBounty(bytes32 bountyId, Statement s, bytes sig)           0x4c00e7f5
    openVault(bytes32 bountyId, bytes32 vaultHash, bytes32 vaultKey)
                                                    [poster]        0xc9b51177
    lapseBounty(bytes32 bountyId)                [after revealEnd]  0x39308ce5
    onVerdict(bytes32 juryId, uint256 outcome, bool failed,
              address[] winners)                    [jury]          0x9d96e0df

Credits and pools:

    withdraw_credit(address to)                                     0x1233f45e
    claim_pool(uint8 pool, uint256 epoch, address to)               0x5ffbb9ba
    roll_pool(uint8 pool, uint256 epoch)                            0xdeccd7f4

Pools: 1 work, 2 creator. Epochs are 604,800 seconds from deployment.
`roll_pool` moves an ended epoch pot that has no weight into the current
epoch. The settlement has no `withdrawCredit`, `claimPool` or `feeBps()`;
the fee is the constant `amount / 10` (`fee_split.vy` `FEE_DIVISOR`).

Views: `listingOf(bytes32) -> Entry` 0xddf09f1c, `orderOf(bytes32) -> Order`
0xd5a014e5, `channelOf(bytes32) -> Channel`, `bountyOf(bytes32) -> Bounty`,
`deposited(bytes32)` 0x1f36edcd, `settled(bytes32)` 0xd945af1d,
`expiryOf(bytes32)` 0x40711fb0, `closed(bytes32)` 0x3fb8c56d,
`openNonce(address)` 0xa857df04, `credit(address)` 0xd5d44d80,
`total_credit()`, `held()`, `pooled()`, `pool_share(uint8,uint256,address)`,
`pool_claimed(uint256,uint8,address)`, `pool_pot(uint256,uint8)`,
`pool_weight(uint256,uint8)`, `weight_of(uint256,uint8,address)`,
`epoch_now()`, `genesis()`, `cap()`, `cap_start()`, `cap_ceiling()`,
`juryFee()`, `nox()`, `bond()`, `jury()`, `team()`, `GRACE()` 0x137d29d9
(86,400 seconds, `settle_channels.vy` `GRACE`), `eip712Domain()` 0x84b0196e
(EIP-5267: fields 0x0f, "NONOS Settlement", "1", the chain id, the
settlement, a zero salt, no extensions).

Events:

    Listed(bytes32 indexed listingId, bytes32 indexed machineId, uint8 kind,
           uint8 priceModel, uint256 price, address payout)
    Delisted(bytes32 indexed listingId)
    Purchased(bytes32 indexed orderId, bytes32 indexed listingId,
              address indexed buyer, uint256 price, bool escrowed)
    OrderClosed(bytes32 indexed orderId, uint8 outcome)
    FeeTaken(bytes32 indexed subject, uint256 fee, uint256 epoch)
    ChannelOpened(bytes32 indexed channelId, address indexed payer,
                  address indexed payee, bytes32 listingId, uint256 amount,
                  uint64 expiry, uint64 openNonce, address reclaimTo)
    ChannelToppedUp(bytes32 indexed channelId, uint256 deposited)
    ChannelSettled(bytes32 indexed channelId, uint256 cumulative, uint256 paid)
    ChannelClosed(bytes32 indexed channelId, uint256 refunded)
    ScoreChallenged(bytes32 indexed listingId, address indexed challenger,
                    bytes32 juryId)
    BountyPosted(bytes32 indexed bountyId, address indexed poster,
                 uint256 reward, uint64 claimEnd, uint64 revealEnd)
    BountyClaimed(bytes32 indexed bountyId, bytes32 indexed machineId,
                  uint8 index, bytes32 solution)
    VaultOpened(bytes32 indexed bountyId, bytes32 vaultHash, bytes32 vaultKey)
    BountyClosed(bytes32 indexed bountyId, uint8 outcome, bytes32 winner)
    PoolClaimed(uint8 indexed pool, uint256 indexed epoch,
                address indexed account, uint256 amount)
    PoolRolled(uint8 indexed pool, uint256 indexed epoch, uint256 into,
               uint256 amount)
    CreditWithdrawn(address indexed account, address indexed to,
                    uint256 amount)

Order outcomes: 1 paid, 2 refunded. Bounty outcomes: 1 won, 2 unmet,
3 lapsed, 4 void.

Structs:

    Listing { uint8 kind; uint8 priceModel; bytes32 unit; uint256 price;
              address payout; bytes32 contentHash; bytes32 claimHash;
              uint256 stake; bytes32 salt; }
    Entry   { bytes32 machineId; Listing listing; bool active;
              bool stakeLocked; uint32 open; }
    Order   { bytes32 listingId; address buyer; uint64 heldUntil; uint8 state;
              uint256 price; }
    Channel { address payer; address payee; address reclaimTo; uint64 expiry;
              uint64 openNonce; bool closed; bytes32 listingId;
              uint256 deposited; uint256 settled; }
    Bounty  { address poster; uint64 claimEnd; uint64 revealEnd; uint8 state;
              uint8 claims; bytes32 vaultCommit; uint256 reward;
              uint256 juryFee; uint256 claimLock; bytes32[8] claimants; }
    Voucher (NOX_WORK_V1.md section 4)

Order state: 1 held, 2 contested, 3 paid, 4 refunded. Bounty state: 1 open,
2 judging, 3 closed.

## Fees and pools

`fee = amount / 10` on every purchase, voucher payment and won bounty
reward. Of each fee, `fee * 3 / 10` is credited to the team address,
`fee / 5` to the epoch creator pool and the rest to its work pool
(`fee_split.vy`). The creator pool is weighted by the payment payout
address or payee; the work pool by majority jurors, one unit each per
settlement verdict. A free listing moves nothing.

The held funds of the settlement are capped: `cap()` is `cap_start` doubled once
per whole year since deployment, at most `cap_ceiling`.

## NoxJury

    open(uint8 subjectKind, bytes32 subjectId, bytes32[] exclude)
         -> bytes32 juryId                      [settlement, client] 0x15e2331c
    draw(bytes32 juryId)                                            0x629374ab
    commitVote(bytes32 juryId, bytes32 machineId, bytes32 commit)
                                                    [operator]      0xce5470d7
    revealVote(bytes32 juryId, bytes32 machineId, uint256 vote, bytes32 salt)
                                                    [operator]      0x8748cb63
    resolve(bytes32 juryId)                                         0x5c23bdf5
    appeal(bytes32 juryId) -> bytes32 appealId                      0xece1de44
    finalize(bytes32 juryId)                                        0x92584d80
    withdrawCredit(address to)                                      0x6c8cc9d9

Subject kinds: 1 bounty, 2 escrowed order, 3 score (the settlement),
4 release claim (the registry). A panel is drawn five blocks after it opens,
by bond weight among active machines with free bond for one seat lock,
seeded by the hash of that block. `vote` is a bitmask of up to eight bits; a bit
passes when three of the five set it. Commit and reveal windows are two days
each. A first panel with fewer than three reveals is drawn again once; any
other such panel fails, and the opener is told `failed`. A first panel
decision can be appealed within two days for a deposit of five seat locks;
the appeal panel excludes the first panel jurors and its decision is
final. The verdict reaches the opener through `onVerdict` at `finalize` or
when the appeal resolves. A juror keeps its seat by revealing the outcome,
or, on a panel that reaches no decision, by revealing at all; each other
juror forfeits up to one seat lock to those who kept theirs.

Views: `panelOf(bytes32) -> Panel`, `decisionOf(bytes32) -> Decision`,
`clientOf(bytes32)`, `appealOf(bytes32)`, `clients(uint256)`,
`credit(address)`, `held()`, `totalCredit()`, `nox()`, `bond()`,
`settlement()`.

Events:

    JuryOpened(bytes32 indexed juryId, uint8 subjectKind,
               bytes32 indexed subjectId, uint64 drawBlock)
    JuryDrawn(bytes32 indexed juryId, bytes32[5] jurors)
    VoteCommitted(bytes32 indexed juryId, bytes32 indexed machineId)
    VoteRevealed(bytes32 indexed juryId, bytes32 indexed machineId,
                 uint256 vote)
    Verdict(bytes32 indexed juryId, uint256 outcome, uint8 majority)
    Decided(bytes32 indexed juryId, uint256 outcome, uint64 appealEnd)
    Appealed(bytes32 indexed juryId, bytes32 indexed appealId,
             address appellant, uint256 deposit)
    VerdictFinal(bytes32 indexed juryId, uint256 outcome, bool reversed)
    SeatsForfeited(bytes32 indexed juryId, bytes32[] jurors, uint256 taken)
    JuryFailed(bytes32 indexed juryId)

Structs:

    Panel    { uint8 subjectKind; uint8 round; uint8 state; uint8 seated;
               uint8 revealed; uint64 drawBlock; uint64 commitEnd;
               uint64 revealEnd; bytes32 subjectId; uint256 seat;
               bytes32[5] jurors; bytes32[5] commits; uint256[5] votes;
               bytes32[] exclude; }
    Decision { uint8 state; uint64 appealEnd; address appellant;
               uint256 outcome; uint256 deposit; bytes32 appealId;
               address[] winners; }

Panel state: 1 open, 2 drawn, 3 resolved, 4 failed. Decision state:
0 none, 1 appealable, 2 appealed, 3 final.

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
`held()`, `totalCredit()`, `juryFee()`, `stake()`, `bond()`, `jury()`,
`treasury()`.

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

## Events the OS decodes

| Event | Reader |
|---|---|
| ChannelOpened | `settle_proto/src/opened_log.rs`: three indexed topics, five data words |
| Purchased | `settle_proto/src/purchased.rs`, `nonos_nox_receipt` `verify/purchase.rs`: three indexed topics, two data words |
| Listed, Delisted, OrderClosed, FeeTaken, BountyPosted, BountyClosed, JuryOpened, JuryDrawn, Verdict, JuryFailed, VerdictFinal, Registered, Slashed, ExitRequested, BondChanged | `settle_proto/src/market` ([market_feed.md](market_feed.md)) |

`nox/vyper/tests/test_os_abi.py` holds the market readers' events to the
compiled contracts: signature, topic0 and indexed parameters.
