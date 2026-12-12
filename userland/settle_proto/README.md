# nonos_settle_proto

The wire of `capsule_nox_settle` (service `nox_settle`, the plan and the plan),
shared by settle and its callers, the meter first. `no_std`, alloc only.

- Header: the 20 bytes of market_proto under the magic "NSTL". A reply payload
  starts with a status, and `reply_body` believes it only for its own call.
- Ops:
  - 1 HEALTHCHECK;
  - 2 BROADCAST: chain_id | raw signed tx -> its hash;
  - 3 is retired: READ view 14 (openNonce) replaces READ_NONCE; EINVAL;
  - 4 CHANNEL_STATE (`ChannelState`), settled read from two hosts;
  - 5 GAS (`Gas`): balance, next nonce, fee suggestions;
  - 6 OPENED (`Opened`): the ChannelOpened event of a transaction, EAGAIN while
    unmined, ENOENT without one. `Opened::from_log` reads the event, its
    topic pinned against its signature;
  - 7 READ (`Read`, `read_reply`): a view by number from `VIEWS`. The caller
    never names `to` or calldata; `view_calldata` holds each argument word to
    its form (an address, a uint8, a uint64, a word);
  - 8 INTENT (`Intent`, `Quote`): `kind_of` checks the calldata selector
    belongs to one of `KINDS` (1 Approve to 29, those of the work jury), and
    `approve_spender` reads the spender of an approve. `padded` is the estimate
    times 6/5;
  - 9 FETCH (`Fetch`, `Page`): 0 RELEASE (an https url, `https_target`, and
    the releaseHash), 2 PAGE (the releaseHash and an offset), 1 ESCROW.
    A page is at most 60 KiB, a release at most 1 MiB. `HeldEscrow` and
    `escrow_page` hold the sealed escrow answer for the pid and buyer_pk
    that asked alone, and drop it once fully paged or idle past
    ESCROW_IDLE_MS; one shorter than SEALED_MIN is EPROTO;
  - 12 DELIVERED: `delivered` reads a Delivered log, `DeliveredKeys` keeps a
    chain, and `keep` holds one scan to MAX_KEYS + 2 pairs whatever a node
    sends, the asked order still kept;
  - 13 PURCHASED (`Purchased`): the Purchased event of a transaction on
    NoxWorkSettlement, the proof of a paid install, EAGAIN while unmined
    and ENOENT without one. `Purchased::from_log` reads it strictly: an
    escrow flag other than 0 or 1, or an address with high bits, is none.
    `receipt_logs` reads a receipt for its own transaction alone, and
    `confirmed` holds what one host proved until a second proves the same,
    for OPENED as well;
  - 14 HEAD (`Head`): chain_id u64 to the number and hash of the block
    HEAD_DEPTH (3) below the host newest, the refBlock a machine
    registration names.
- Statuses: the Linux errnos settle answers, EIO for two hosts that disagree
  and ENETDOWN for a route that is down (settle never goes Direct).
- Every view and the selector of every kind is pinned by a test against its
  signature. A signature `T` is OrderTerms' tuple and its `V` is that of Voucher,
  which a test pins against the Voucher type of nonos_nox_config.

```sh
cargo test
```

`fuzz/` runs `replies`: every reply and request settle reads, round
tripped, with its corpus kept beside it.
