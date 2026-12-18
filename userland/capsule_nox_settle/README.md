# capsule_nox_settle

## Role

`capsule_nox_settle` reads the chain and broadcasts for the meter, the wallet
and the store. It holds no key. It reads views from a fixed table,
checks and quotes intents against a fixed kind table (refusing any that sends
ETH, as no call of any kind is payable), fetches a release
bytes and verifies their hash, and sends transactions a key holder signed. Its
wire is `settle_proto`.

```text
meter (payment) / wallet / store
        |  settle_proto: READ, INTENT, GAS, CHANNEL_STATE, OPENED, BROADCAST, FETCH, SETTLE
        v
capsule_nox_settle --> Route::for_wallet(): the Nym mixnet or Tor
                   --> an RPC host (TLS by nonos_tls, the chain checked)
```

## Microkernel contract

```text
CAPSULE_REQUIRED_CAPS = 0x3C
```

Network, IPC, Memory and Crypto (nonos_tls draws its randomness through
Crypto). There is no FileSystem and no key. Service `service:5200:nox_settle`;
replies go to its own kernel reply endpoint, 0x1_0000_0024 (port 5201).
Every argument reaches an RPC host or a URL, so each op answers only its
callers (settle_proto `callers`, v1.4.7), by which registry names the
kernel-stamped sender owns: HEALTHCHECK anyone; BROADCAST payment and the
wallet; CHANNEL_STATE, GAS, OPENED, PURCHASED, HEAD, READ and INTENT those two, app.store,
market.index and the installer; FETCH app.store and market.index; SETTLE
the wallet and the installer.

`nonos-capsule-nox-settle` turns it on. It is in `networkFeatures`
(tools/nix/config.nix), so the airgapped image drops it, and no profile array
names it: the project adds it to one after signing. The kernel mirror
is `src/userspace/capsule_nox_settle`; init spawns it after the meter
(`spawn_plan/nox_settle.rs`).

## The route

Every connection goes over `Route::for_wallet()`: Nym, else Tor, never Direct.
A route that is down answers ENETDOWN. One RPC host is asked per chain, the
list of the wallet; a failure moves to the next, and a host swapped in must
first answer eth_chainId with the chain id. CHANNEL_STATE reads `settled` from
a second host as well and answers EIO when the two disagree, and so does READ
for claimOf of the release registry. orderOf and credit of the escrow,
releaseOf of the listing registry and reproduced of the release registry are
read from storage, not eth_call, at an anchor block; reproduced is recomputed
from the proven claim and the time of that block (`src/chain/reproduced.rs`). On
mainnet the anchor is the execution block of a beacon head the sync committee
signed (nonos_beacon_light): from a checkpoint root built into settle (the
finalized block at slot 15891840), each beacon host in `net/beacon.rs` is
asked for its finality update, the store catches up through signed updates,
and the newest head that verifies wins. A beacon read names no account or
order, only the checkpoint and a period, over the same route. No RPC host is
trusted for the anchor, and one honest beacon host keeps it fresh. On the
local test chain of a devnet build, which has no beacon chain, the anchor is
the head two hosts confirm, whose header must hash to the hash both name.
Other chains have no anchor and answer ENOENT. One eth_getProof at the anchor
must then prove the escrow account, a code hash equal to the pin, and the
words the view answers (four Order words, one credit word, or the four words
of a listing row) against its state root. Any broken node, extra node or other
slot is EPROTO. A host can still refuse to answer, but it cannot change the
answer. OPENED takes the event a receipt proves only once a second host
proves the same event: another event or none there is EIO. PURCHASED proves
the order its event names from Settlement storage at the anchor, so an
order unlike the event is EIO. A
release is fetched over https with the chain of the host checked, at most 1
MiB, and a redirect is refused, never followed.

Limits on log reads: by address and topic0 only, from each
chain scanned-to mark (kept in memory, so the first read after a start
is from deploy_block) to a head two hosts confirm. A deploy_block of 0 is
refused, never read from genesis; a range past 20 years of the chain
blocks is EPROTO. Past MAX_KEYS or MAX_ROWS the cache of a chain goes full: each
miss then reads that the whole history of the chain again, and settle logs one line,
once per chain, naming the chain and the cache and no ids.

Stated: the reads of settle the circuits of share net.anon, so an RPC operator can link
what one device reads. No unlinkability at the RPC is claimed.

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
