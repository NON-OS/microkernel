# Installing a paid work listing

How the OS sells a catalogue entry through a NoxWorkSettlement listing,
and what the install gate of the market reads from the chain before init
installs it. The code is in the OS (`marketplace_abi`, `capsule_market`,
`capsule_wallet_nonos`, `capsule_app_store`, `nonos_nox_meter`,
`payment_proto`, with tests in `market_proofs` and `wallet_proofs`); every
chain read goes through settle, and nothing here adds a contract call.

## The catalogue entry

A schema the commerce block of 3 entry has the settle mode
`nonos_marketplace_abi::SettleMode::Work` (byte 3):

| Commerce field | Meaning under Work |
|---|---|
| `bond_id` | the NoxWorkSettlement listing id (`Ids.listing`) |
| `payee` | the listing `payout` |
| `unit` | `UNIT_INSTALL` |
| `unit_price` | the listing `price`, in NOX wei |

The price of the entry is OneTime at `unit_price`, with no period.

The listing id is `Ids.listing(settlement, machineId, contentHash, salt)`.
Under Work, `contentHash` is the entry catalogue id
(`marketplace_abi::listing_id` of the publisher key and the app id) and
`salt` is the keccak of the app id, both known before the index is signed.
One purchase covers every release of the entry, and the market still holds
each release to its own package pin. The List call of the wallet refuses an
entry whose `bond_id` is not the id of the listing it would send.

Payment under Work gates installation; the package bytes are the same for
everyone. A seller that needs the bytes withheld until payment sells under
escrow.

## Buying

The store shows the price and a Buy action. Buying is the wallet
consent, then the BUY of the meter (`payment_proto` op 22): `approve(settlement,
price)` and `buy(listingId, price)`, signed by the key of the meter. The meter
keeps the order only for a settle PURCHASED naming the meter as buyer, that
listing and that price, paid outright. It records `(chain, listing id,
order id)` in its state file and answers OWNED (op 23) with the order id
and its address.

## The install gate

For a Work entry, the bond byte of INSTALL_READY stands for two readings:
1. The listing (settle view 80, `listingOf`): read less than an hour ago,
   price model paid, and price, unit and payout equal to the commerce
   those of block. Any difference is `WorkListingDiffers`.
2. The order (meter OWNED, then settle view 82, `orderOf`): state Paid,
   for this listing, bought by the address of the meter. No order is
   `NotBought`.

Both readings come from the chain. Init asks INSTALL_READY again before
every install, so the gate holds when the store is bypassed.

## Limits

- It does not stop the package being installed from its mirror on another
  system.
- It does not judge the machine of the listing at install time. The contract
  refuses a purchase from the listing of an ineligible machine, and a completed
  purchase stands if the machine later leaves.
