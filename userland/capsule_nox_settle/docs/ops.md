# capsule_nox_settle: the contracts it names and its ops

This page covers the contracts the capsule names and each op it answers.

## The contracts it names

A config contract is used only if it is deployed and passed its checks, made
at start and again on first use when the network was not there:

- the NOX of its chain runs its final implementation (D11): noxVersion() is
  `NONOS_NOX_FINAL` and the code behind the proxy is the pinned runtime
  (`nonos_nox_config` final_token);
- the eip712Domain() of the settlement, the escrow, the bond and the
  listing registry is exactly the domain of the config;
- the escrow MAX_DELIVERY() and DISPUTE_WINDOW() are those of the config;
- the Shield pool amountPolicy() is the AmountPolicy of the config.

The bond is NoxMachineBond (`nox/vyper/src`), which has no UNBOND_DELAY()
or escrow(), so neither is read.

One that fails is not deployed (ENOENT) until the next start. Before each
intent D11 is read again for `to`, and for the spender of an approve.

## Ops

ASYNC (header flags bit 0) is taken from the registry pid of the payment only, else
EINVAL; its answer goes back with mk_ipc_send_to_pid, echoing op, flags and
id, into the service inbox of the meter (v1.4.15).

- LISTING (11): the current releases of a listing from the config registry
  Published and Withdrawn logs (topic0 only, pages of 10000 blocks from
  deploy_block), newest first, at most 16, a withdrawn release never. A
  per-chain cursor keeps the rows read so far (at most 1024), so a later call
  reads only new blocks; once full, each call rescans for its own listing.
  Rows are hints for the checks of the market.
- READ: a view of the table by number; the caller never names `to` or
  calldata. The raw ABI return, as words.
- INTENT: the selector of the calldata must belong to its kind, and an approve
  spender must be the config Settlement, Escrow or Bond. The quote is `to`,
  the next nonce of the sender, the estimate of the node times 6/5 and fee suggestions.
  Settle returns no calldata and changes none.
- GAS: balance, next nonce and fee suggestions (eth_feeHistory: the median
  tip, at least 0.01 gwei, and twice the next base fee plus the tip). The
  signer bounds them.
- CHANNEL_STATE, OPENED, BROADCAST: as the plan. The hash of a broadcast must be
  keccak256 of the bytes sent.
- PURCHASED (13): the Purchased event a transaction emitted on the config
  Settlement (NoxWorkSettlement), the proof of a paid install. Like OPENED
  it is EAGAIN while the transaction is unmined and ENOENT if it reverted or
  emitted none. The listing, buyer, price and hold of the order the event
  names must match its stored Order at the anchor; EAGAIN while the anchor
  does not hold it yet. One host serves the receipt; the order is proven.
- HEAD (14): eth_blockNumber, then eth_getBlockByNumber for the block
  HEAD_DEPTH below it, its number and hash. A block of another number is
  EPROTO. The bond contract reads the same hash by blockhash(), so a host
  that answered another one costs a registration that does not estimate.
- FETCH: RELEASE fetches a release document (one schema 3 release in the
  index encoding, the plan) and holds it only if it decodes whole and
  keccak256 of its v3 signing form, recomputed from the decoded release, is
  the releaseHash asked; it answers the first page; PAGE pages through the one
  release held. ESCROW is EINVAL until B5.
- SETTLE (op 10): one drain round on a chain. Settle reads the meter
  vouchers (DRAIN LIST), keeps those whose channel the config Settlement
  holds open with settled below their cumulative (at most twelve), quotes
  the gas of the meter, estimates settle() (encoded here only for the estimate),
  has the meter build and sign its own (DRAIN SIGN), and broadcasts it. The
  reply names the transaction and what it carries; ENOENT when nothing is
  owed. Settle also drains five minutes after start and every six hours.
