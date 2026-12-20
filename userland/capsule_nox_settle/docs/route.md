# capsule_nox_settle: microkernel contract and the route

This page covers what the capsule asks of the microkernel and the route its
requests take to an RPC host.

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
from the proven claim and the time of that block (`userland/capsule_nox_settle/src/chain/reproduced.rs`). On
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
