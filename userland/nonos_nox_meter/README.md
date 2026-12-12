# nonos_nox_meter

The accounting of the meter, without the capsule around it: `no_std` and pure,
built for `x86_64-nonos-user` and tested on the host. `capsule_payment` (the
meter, the plan) links it.

- `voucher`: the Voucher struct of the plan as the nine canonical words the
  keyring signs, its struct hash, and `ChannelKey::id`, keccak of
  `abi.encode(CHANNEL_TAG, chainId, settlement, payer, payee, listingId,
  openNonce)`.
- `typed`: the `OP_SIGN_TYPED_DATA` (op 30) request for table entry 1 and its
  181-byte reply. The caller supplies no type string or domain.
- `usage` and `merkle`: one charge as an OZ standard-tree leaf, and the
  sorted-pair root over the charges of a voucher.
- `channel`: a prefunded channel. `charged` refuses past the deposit, at or
  past expiry, on overflow, and on a frozen channel. `synced` raises the
  settled floor only up to the largest cumulative this meter signed; a
  report above that (a lying RPC, or a file rolled back past a voucher the
  chain has seen) freezes the channel instead (v1.3, E13). `voucher`
  builds the newest voucher with the expiry of the channel, which the
  contract requires; the caller never picks one.
- `budget`: the caps of the project, global and per listing, with an expiry. The
  default allows nothing; `fresh` is a new allowance from SET_BUDGET.
- `state`: the two together. Every change returns a new value, which the
  capsule writes to disk before anything is signed from it. A full channel
  table forgets only a channel past expiry and fully settled.
- `persist`: the state file (`NXMT` v4: the last settle, each channel
  `carried`, and the last daily retry), always `FILE_LEN` bytes because the
  vfs replaces a record only at its own length, and tagged under a key only
  the meter can derive, since any FileSystem holder can unlink and recreate
  the name.
- `open`: The two calls of OPEN. `open_plan` is START approve and open at the
  the next two nonces of the meter, refused for a zero amount, a tip above the fee
  cap, or ETH short of gas for both; their calldata is encoded here, with
  pinned selectors, and `sign_tx_request` is the op 25 body of the keyring.
  `confirmed` is CONFIRM check of the ChannelOpened event.
- `buy`: a paid install on NoxWorkSettlement. `buy_plan` is approve then
  `buy` at the next two nonces of the meter, under the same fee and gas caps as
  OPEN, with the calldata of the buy taken from `nonos_nox_work`. `bought` keeps
  settle PURCHASED only when it is this meter purchase of the listing
  at the asked price, paid outright rather than held in escrow. BUY
  (op 22) is a wallet op; its START runs as `flow::Work::Buy`.
  `Owned` is what BUY CONFIRM keeps per (chain, listing), the later
  purchase replacing the earlier, in the bought file (`encode_owned`,
  "NXBT" v1, MAX_OWNED rows, fixed length). OWNED (op 23) is the `Gate`
  those of role: market.index and app.store.
- `settle`: DRAIN SIGN `settle_plan`, the settle() calldata, and the
  TOPUP and CLOSE plans. Another settle() is signed only for a newer voucher
  than the last one carried, at the nonce of that one, or, once the account
  nonce has passed it, for the same vouchers at most once a day; every plan stays
  under the fee caps, and a settle() under `SETTLE_GAS_MAX`.
- `channel`: no charge within `CHARGE_MARGIN` (a day) of expiry.
- `root`: the label the root of the meter is derived under, 0x01 (C2c bound
  prefix) then "nonos.meter.root.v1".
- `caller`: which registry names may call which op.
- `pay`: `priced`, which refuses a PAY v2 request (`nonos_payment_proto`)
  unless the release is trusted and every word equals its signed commerce
  block.
  `landing`, the charge decision of PAY: channel by payee, budget, unit.
  `funded`, the bit of FUNDED for app.store: `priced` then `landing` on one unit.
- `state::ChainView`: settle CHANNEL_STATE; a closed channel takes no
  further charge.
- `wire`: the state of the meter as the ACCOUNT of payment_proto and DRAIN replies,
  and the body of SET_BUDGET as a fresh allowance. The byte layouts are
  payment_proto.

Hashes are injected through `nonos_marketplace_abi::Keccak`.

## What the tag does not stop

A genuine older state file, replayed, restores budget the project has since
spent. Channel deposits bound it, and a channel the chain has settled past
the record of the file freezes. Closing it needs a monotonic counter, such as a
TPM NV index, which is later work.

## Tests

125 host tests in `tests/`, BUY in `open/buy.rs`, with `sha3` as a
dev-dependency, so every hash is checked against an independent
implementation.

```sh
cd userland/nonos_nox_meter
cargo test
cargo build --release -Zbuild-std=core,alloc --target ../x86_64-nonos-user.json
```

`fuzz/` runs `state`: any bytes as the state file, the order table, the
owned table, one order, one owned row or a kept escrow offer are read or
refused, never a panic, and what is read writes back to exactly the bytes
it came from. Its corpus is kept beside it.
