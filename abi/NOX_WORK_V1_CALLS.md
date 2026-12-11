# NOX work payment ABI, version 1: the contracts' calls

Sections 6 to 9 of [NOX_WORK_V1.md](NOX_WORK_V1.md), which gives the
contracts and config slots (1), the token rules (2), the identifiers (3),
the typed data (4) and the TPM quote (5) these calls use. The numbering is
those of that page, so a citation of "abi/NOX_WORK_V1.md section 7" is section 7
here.

## 6. NoxMachineBond

    struct Registration { bytes32 ekHash; bytes32 akX; bytes32 akY;
                          address operator; address owner; bytes32 release;
                          uint64 refBlock; }

    register(Registration r, bytes quoteInfo, bytes32 sigR, bytes32 sigS,
             bytes32[] enrolProof, uint256 amount) -> bytes32 machineId
    reattest(bytes32 machineId, bytes32 release, uint64 refBlock,
             bytes quoteInfo, bytes32 sigR, bytes32 sigS)        [operator]
    topUpBond(bytes32 machineId, uint256 amount)                  [anyone]
    requestExit(bytes32 machineId)                                [owner]
    withdrawBond(bytes32 machineId)          [owner, 21 days after exit]
    proveEquivocation(Statement a, bytes sigA, Statement b, bytes sigB)
    proveContradiction(Statement s, bytes sig)
    withdrawCredit(address to)

Views: `machineOf(bytes32)`, `releaseOf(bytes32)`,
`attestedRelease(bytes32,uint32)`, `isActive(bytes32)`, `freeBond(bytes32)`,
`credit(address)`, `totalActiveBond()`, `eip712Domain()`.

Timelock only: `publishRelease(bytes32 pcrSelectHash, bytes32 pcrDigest,
bytes32 sourceHash)`, `setEnrolRoot(bytes32,bool)`, `setMinBond(uint256)`,
`setCap(uint256)`. Timelock or guardian: `revokeRelease(bytes32)`,
`pause()`; timelock only: `unpause()`. A pause stops register, reattest and
top-ups; exit, withdrawal, proofs and credit withdrawal never pause.

Events:

    Registered(bytes32 indexed machineId, address indexed operator,
               address indexed owner, bytes32 release, uint256 amount)
    Reattested(bytes32 indexed machineId, uint32 attestation, bytes32 release)
    BondChanged(bytes32 indexed machineId, uint256 bond, uint256 locked)
    ExitRequested(bytes32 indexed machineId, uint64 withdrawableAt)
    BondWithdrawn(bytes32 indexed machineId, address indexed to, uint256 amount)
    Slashed(bytes32 indexed machineId, uint8 indexed reason,
            address indexed prover, uint256 amount)
    ReleasePublished(bytes32 indexed release, bytes32 sourceHash)
    ReleaseRevoked(bytes32 indexed release)
    EnrolRootSet(bytes32 indexed root, bool accepted)
    CreditWithdrawn(address indexed account, address indexed to, uint256 amount)

## 7. NoxWorkSettlement

    struct Listing { uint8 kind; uint8 priceModel; bytes32 unit; uint256 price;
                     address payout; bytes32 contentHash; bytes32 claimHash;
                     uint256 stake; bytes32 salt; }

Listing kinds: 1 APP, 2 SKILL_PACK, 3 MODEL_PACK, 4 SERVICE. Price models:
0 FREE, 1 PAID, 2 PER_USE, 3 ESCROWED. `contentHash` is the sealed-test
hash (apps) or package hash (packs); `claimHash` is the score claim a pack is
sold on. `stake` is locked from the bond of the machine while listed.

Listings and orders:

    list(Listing l, Statement s, bytes sig) -> bytes32 listingId
    delist(bytes32 listingId)                   [listing the operator of the machine]
    buy(bytes32 listingId, uint256 maxPrice) -> bytes32 orderId     [PAID]
    buyEscrowed(bytes32 listingId, uint256 maxPrice) -> bytes32 orderId
    confirm(bytes32 orderId)                    [buyer releases escrow]
    collect(bytes32 orderId)                    [payout, after the window]
    contest(bytes32 orderId)                    [buyer, within the window]
    challengeScore(bytes32 listingId)           [anyone, deposit = stake]

Pay-per-use channels, the existing calls of the meter:

    open(address payee, bytes32 listingId, uint256 amount, uint64 expiry,
         address reclaimTo) -> bytes32 channelId
    topUp(bytes32 channelId, uint256 amount)
    settle(Voucher[] vouchers, bytes[] sigs)
    close(bytes32 channelId)                    [anyone, after expiry+GRACE]

Bounties:

    post(bytes32 vaultCommit, uint256 reward, uint64 claimEnd,
         uint64 revealEnd) -> bytes32 bountyId
    claimBounty(bytes32 bountyId, Statement s, bytes sig)   [kind CLAIM]
    openVault(bytes32 bountyId, bytes32 vaultHash, bytes32 vaultKey) [poster]
    lapseBounty(bytes32 bountyId)               [anyone, after revealEnd]

Payouts and pools:

    withdrawCredit(address to)
    claimPool(uint8 pool, uint64 epoch, address to)  [pool 1 work, 2 creator]

Timelock only: `setFeeBps(uint16)` (at most 1000), `setCap(uint256)`,
`setJuryFee(uint256)`. Guardian or timelock: `pause()`; timelock: `unpause()`.
A pause stops list, buy, buyEscrowed, open, topUp, post, claimBounty,
contest and challengeScore. It never stops settle, close, confirm, collect,
lapse, verdicts, `withdrawCredit` or `claimPool`. No role can move a
balance it was not credited.

Views: `feeBps()`, `GRACE()`, `deposited(bytes32)`, `settled(bytes32)`,
`expiryOf(bytes32)`, `closed(bytes32)`, `openNonce(address)`,
`credit(address)`, `listingOf(bytes32)`, `orderOf(bytes32)`,
`bountyOf(bytes32)`, `eip712Domain()`.

Events (the channel event is the meter, unchanged):

    ChannelOpened(bytes32 indexed channelId, address indexed payer,
                  address indexed payee, bytes32 listingId, uint256 amount,
                  uint64 expiry, uint64 openNonce, address reclaimTo)
    ChannelSettled(bytes32 indexed channelId, uint256 cumulative, uint256 paid)
    ChannelClosed(bytes32 indexed channelId, uint256 refunded)
    Listed(bytes32 indexed listingId, bytes32 indexed machineId, uint8 kind,
           uint8 priceModel, uint256 price, address payout)
    Delisted(bytes32 indexed listingId)
    Purchased(bytes32 indexed orderId, bytes32 indexed listingId,
              address indexed buyer, uint256 price, bool escrowed)
    OrderClosed(bytes32 indexed orderId, uint8 outcome)
    BountyPosted(bytes32 indexed bountyId, address indexed poster,
                 uint256 reward, uint64 claimEnd, uint64 revealEnd)
    BountyClaimed(bytes32 indexed bountyId, bytes32 indexed machineId,
                  uint8 index, bytes32 solution)
    VaultOpened(bytes32 indexed bountyId, bytes32 vaultHash, bytes32 vaultKey)
    BountyClosed(bytes32 indexed bountyId, uint8 outcome, bytes32 winner)
    FeeTaken(bytes32 indexed subject, uint256 fee, uint64 epoch)
    CreditWithdrawn(address indexed account, address indexed to, uint256 amount)

Which of these the OS decodes, and what holds them to one shape:

| Event | Read by | Held by |
|---|---|---|
| ChannelOpened | settle_proto `opened_log.rs` (the meter and `capsule_nox_settle` confirm a channel open with it) | `test_theChannelOpenedLogIsTheShapeTheOsReads` (`LogParity.t.sol`): three indexed topics, five data words |
| Purchased | settle_proto `purchased.rs`, `nonos_nox_receipt` `verify/purchase.rs` | `test_thePurchasedLogIsTheShapeTheOsReads`: three indexed topics, two data words |

No OS code reads Listed or Delisted yet. Version 1 deploys no
ListingRegistry (`listing_registry` and `escrow` are `None` in
`nonos_nox_config` deployment tables), so the OS Published, Withdrawn
and Delivered scans do not run, and no scan reads listings from the
settlement in their place.

## 8. Fees and pools

`fee = amount * feeBps / 10000` on every settled payment (purchase, voucher
settle, bounty payout). Of each fee: `fee / 10` to the credit of the treasury,
`fee * 2 / 10` to the creator pool, the rest to the work pool. Epochs are
seven days from deployment. In epoch `e`:
- the creator pool is shared by listing payout address, in proportion to the
  fees their listings paid;
- the work pool is shared by machine owner, in proportion to jury seats
  served on the winning side.

Free installs earn nothing on chain. A device farm buying its own listings
pays a fee `f` and recovers at most `0.2 f` from the creator pool.
ECONOMICS works the cases.

## 9. NoxJury

Juries of five, drawn by bond weight among active machines with the free
bond to cover a seat. Settlement opens a jury for a bounty, a contested
order or a challenged score. NoxJury holds no funds.

    draw(bytes32 juryId)                     [anyone, after the draw block]
    commitVote(bytes32 juryId, bytes32 machineId, bytes32 commit) [operator]
    revealVote(bytes32 juryId, bytes32 machineId, uint256 vote, bytes32 salt)
    resolve(bytes32 juryId)                  [anyone, after reveals]

The seed is `blockhash(drawBlock)` for a block fixed when the jury opens.
`vote` is a bitmask: bit i set means claim i passes. A bit passes when at
least three of the five set it. A jury with fewer than three reveals is
drawn again once, then fails, and the status quo stands.

Events:

    JuryOpened(bytes32 indexed juryId, uint8 subjectKind,
               bytes32 indexed subjectId, uint64 drawBlock)
    JuryDrawn(bytes32 indexed juryId, bytes32[5] jurors)
    VoteCommitted(bytes32 indexed juryId, bytes32 indexed machineId)
    VoteRevealed(bytes32 indexed juryId, bytes32 indexed machineId,
                 uint256 vote)
    Verdict(bytes32 indexed juryId, uint256 outcome, uint8 majority)
