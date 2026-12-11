# NOX work contracts: settlement calls, events and structs

The external interface of NoxWorkSettlement in `nox/vyper/src`, as Vyper
0.4.3 compiles it, with each selector; the other work contracts are on
[NOX_WORK_V1_CALLS.md](NOX_WORK_V1_CALLS.md), which also gives the
conventions this page follows. Every selector and event below is reproduced
by

    vyper -f abi,method_identifiers nox/vyper/src/NoxWorkSettlement.vy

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
4 service). Price models: 0 free, 1 paid, 2 per use, 3 escrowed. The
`stake` of a listing, at least `seatLock()`, is locked in the bond of the machine until it is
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
`roll_pool` moves the pot of an ended epoch that has no weight into the current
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
`fee / 5` to the creator pool of the epoch and the rest to its work pool
(`fee_split.vy`). The creator pool is weighted by the payout of the payment
address or payee; the work pool by majority jurors, one unit each per
settlement verdict. A free listing moves nothing.

The held funds of the settlement are capped: `cap()` is `cap_start` doubled once
per whole year since deployment, at most `cap_ceiling`.
