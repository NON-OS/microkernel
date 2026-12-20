# NOX work settlement: events, structs, fees and pools

This page covers the events and structs of NoxWorkSettlement, then its fees,
pools and the cap on held funds.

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
