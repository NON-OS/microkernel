# NOX work settlement: calls and views

This page covers the calls and views of NoxWorkSettlement: listings and
orders, pay-per-use channels, bounties, credits and pools.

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
