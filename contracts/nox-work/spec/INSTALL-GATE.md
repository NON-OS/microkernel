# Installing a paid work listing

Status: EXISTS in the OS and tested on the host (market_proofs,
wallet_proofs, the meter and payment_proto tests). Not yet walked on a
development image: the development catalogue has no Work entry (GATES). This page says how a
listing sold once on NoxWorkSettlement reaches the store, how a machine
buys it, and what the install gate checks of the market before init installs
it. Every piece that reads the chain reads it through settle; nothing here
adds a contract call.

## The catalogue says it is a work listing

A schema the commerce block of 3 entry gains a fourth settle mode
(`nonos_marketplace_abi::SettleMode::Work`, byte 3):

| Commerce field | Meaning under Work |
|---|---|
| `bond_id` | the NoxWorkSettlement listing id (`Ids.listing`), not a ListingBond id |
| `payee` | the listing `payout` |
| `unit` | `UNIT_INSTALL` |
| `unit_price` | the listing `price`, in NOX wei |

The shown price of the entry is OneTime at `unit_price`, with no period
(`price_verdict`).

The id of the listing is `Ids.listing(settlement, machineId, contentHash,
salt)`. The hash of every release covers the commerce block, and the block
holds that id, so the listing cannot sell a release hash. Under Work its
`contentHash` is the entry catalogue id (`marketplace_abi::listing_id`
of the publisher key and the app id), and its salt is the keccak of the
app id. Both are known before the index is signed. One purchase therefore
covers every release of the entry, and the market still holds each
release to its own package pin. The List call of the wallet refuses an entry
whose `bond_id` is not the id of the listing it would send.

Before Work existed, the wallet listed "paid once" from a Free commerce
block with a OneTime price. The price gate of the market refuses that pair as a
contradiction, so such a listing could never install. Work replaces it.

Payment under Work is the gate of the operating system, not encryption: the
package is the same bytes for everyone, as under Voucher. A seller who
needs the bytes withheld until payment sells under Escrow.

## Buying

The store shows a Work listing price and a Buy action. Buying is the
the consent of the wallet, then the BUY of the meter (payment_proto op 22):
approve(settlement, price) and buy(listingId, price), signed by the
the key of meter. BUY CONFIRM keeps the order only for settle PURCHASED
naming the meter as buyer, that listing and that price, paid outright.

The meter records `(chain, listing id, order id)` in its state file, so a
reinstall after a reboot needs no second purchase. It answers OWNED
(op 23) with the order id and its own address for a listing it bought.

## The install gate

The bond byte of INSTALL_READY, for a Work entry, stands for two readings
instead of a ListingBond:
1. **The listing** (settle view 80, `listingOf`): read under an hour ago,
   price model PAID, and its price, unit and payout equal to the commerce
   those of block. Any difference is `WorkListingDiffers`.
2. **The order** (meter OWNED, then settle view 82, `orderOf` on the
   settlement): state Paid, for this listing, bought by the meter
   address. No order is `NotBought`, which the store reads as "Buy first".

Neither reading is the store or the word of the meter alone: the order and
the listing are both read from the chain. An order that settles later as
Refunded stops passing at its next reading. Init asks INSTALL_READY again
before every install (I-C5), so the gate holds even when the store is
bypassed.

## What this does not do

- It does not stop someone fetching the package from its mirror and
  installing it on another system. That is the nature of an unencrypted
  sale.
- It does not judge the machine behind the listing at install time. The
  contract refuses a purchase from the listing of an inactive machine, and a
  purchase made stands if the machine later leaves.
