# nonos_payment_proto

The wire of the meter (service `payment`, the plan and the plan), shared by the
meter and every caller: `no_std`, alloc only, no syscalls.

- Header: the 20 bytes of market_proto under the magic "NPAY" (`frame`,
  `header`). A reply echoes op, flags and request id, and its payload starts
  with a status. `reply_body` believes a reply only for its own call.
- Bodies, every length explicit, all LE: `PayRequest` (PAY v2, lp is a u16
  length), `SetBudget`, `Account`, `VoucherRecord` and `Drain`; the two forms of DRAIN
  (`DrainRequest`: LIST, and SIGN with `DrainSign`); OPEN `OpenStart` and
  `OpenConfirm`; TOPUP `TopUp` and CLOSE `Close`; BUY `BuyStart`
  (`0 | chain_id u64 | listing_id[32] | price u128`) and `BuyConfirm`
  (`1 |` the same `| buyTx[32]`), read by `parse_buy`.
- OWNED `OwnedAsk` (`chain_id u64 | listing_id[32]`) and `OwnedReply`
  (`order_id[32] | meter[20]`).
- Ops 1 to 23, and every status the meter answers, its own below -1000:
  ENOPERSIST, EFROZEN and EGAS.

ORDER_* bodies land with B5.

```sh
cargo test
cargo build --release -Zbuild-std=core,alloc --target ../x86_64-nonos-user.json
```
