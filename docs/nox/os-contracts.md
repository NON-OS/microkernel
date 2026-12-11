# What the OS needs on chain

This page lists each on-chain record or payment the operating system
expects, the contract in `nox/vyper/src` that serves it, and what that
contract does with NOX. None of the contracts is deployed yet. This Vyper
set, deployed by `nox/vyper/tools/deploy_plan.py`, is the only deployable
set; the Solidity contracts in `nox/package/contracts` are a test reference
for the differential fuzz and are never deployed. The contracts are
specified in `nox/vyper/docs/specification.md`, their trust in
`nox/vyper/docs/threat-model.md`, their money in `nox/vyper/docs/economics.md`,
and their interface to the OS in `abi/NOX_WORK_V1.md`,
`abi/NOX_WORK_V1_CALLS.md` and `abi/NOX_WORK_V1_SETTLE_CALLS.md`. Each OS feature and the contract that serves it
is listed in [`os-features.md`](os-features.md).

## The token

$NOX is the ERC-20 at `0x0a26c80Be4E060e688d7C23aDdB92cBb5D2C9eCA`. Its
proxy runs the final implementation, with no upgrade path, blacklist, pause
or mint; its Safe can only lower the tax on the listed pair. Transfers
between a wallet and a contract are untaxed, so every payment in
[`os-features.md`](os-features.md) arrives
whole, and `nox_flow.vy` refuses one that does not.

| Fact | Value | Command |
|---|---|---|
| Implementation | `0x961df76e76c4455fb7580A5E0330F03e4C07d409` | `cast storage 0x0a26c80Be4E060e688d7C23aDdB92cBb5D2C9eCA 0x360894a13ba1a3210667c828492db98dca3e2076cc3735a920a3ca505d382bbc --rpc-url "$ETH_RPC_URL"` |
| Upgrade block | 26,574,147 | `jq .deployed.upgrade_block nox/vyper/tools/final_token_pin.json` |
| Version string | `NONOS_NOX_FINAL` | `cast call 0x0a26c80Be4E060e688d7C23aDdB92cBb5D2C9eCA "noxVersion()(string)" --rpc-url "$ETH_RPC_URL"` |
| Buy and sell tax | 0 and 300 basis points (first two words) | `cast call 0x0a26c80Be4E060e688d7C23aDdB92cBb5D2C9eCA "fees()(uint256,uint256,uint256,uint256,uint256,uint256,uint256)" --rpc-url "$ETH_RPC_URL"` |

## How the OS reaches the chain

Every OS call to a contract goes through two tables in
`userland/settle_proto/src`: `kinds.rs` (the calls the wallet and meter may
sign, by selector) and `views.rs` (the reads, by number). Addresses, EIP-712
domains, tags and price units are in `userland/nonos_nox_config`.
`capsule_nox_settle` reads and broadcasts over Nym or Tor and holds no key;
the wallet (`capsule_wallet_nonos`) and the meter (`capsule_payment`) sign
through the keyring. The wallet has two market modes
(`capsule_wallet_nonos/src/wallet/publisher/market.rs`): Work, served by the
work contracts, with release rows on a ListingRegistry, served by
`NoxListingRegistry`, bound to a bonded machine, and their anchors on a
ProofAnchor, served by `NoxProofAnchor`, where those slots are deployed;
and Listing, which calls an Escrow, served by `NoxChunkEscrow`, the same
ListingRegistry and ProofAnchor, and a ListingBond that exists in no
source tree here.

## Token reads after the final upgrade

The final implementation removed the blacklist and swap settings and their
getters. Against it, `isBlacklisted(address)`, `blacklisted(address)`,
`autoSwapEnabled()` and `v2Initialized()` revert; `feeExempt(address)`,
`paused()` (false), `fees()`, `autoSwapThreshold()` and `maxAutoSwapChunk()`
answer. Each is reproduced by

    cast call 0x0a26c80Be4E060e688d7C23aDdB92cBb5D2C9eCA "<signature>" [address] --rpc-url "$ETH_RPC_URL"

Two OS paths read removed getters:

- `userland/capsule_nox_settle/src/chain/flags.rs` (D11) clears an address
  only when `feeExempt` is true and `isBlacklisted` is false, and treats a
  revert as false. Against the final token every address fails the check.
- `userland/shield_core/src/evm/swap/reads.rs` reads `blacklisted`,
  `autoSwapEnabled` and `v2Initialized`, which revert.

`userland/nonos_nox_config/README.md` describes the token as it was before
the final implementation.

## OS and Vyper ABI differences

The Vyper set is the source of truth, and the OS tables follow it.
`nox/vyper/tests/test_os_abi.py`, part of [`nox/vyper/tools/run_tests.sh`](../../nox/vyper/tools/run_tests.sh), compiles
the set with the pinned vyper and fails when an entry of `kinds.rs`,
`views.rs` or `market/topics.rs` has no function or event of the same
signature, selector, argument forms and indexed parameters in the contract
its slot names. Each config slot is served by a contract of the set
(`Settlement`, `PublisherBond`, `Jury`, `ReleaseRegistry`, `Escrow` by
`NoxChunkEscrow`, `ProofBounty` by `NoxProofBounty`, `ListingRegistry` by
`NoxListingRegistry`, `ProofAnchor` by `NoxProofAnchor`), has none
(`NoxToken`, `AmountPolicy`), or is
exempt (`ShieldPool`: the deployed Sepolia pool, Solidity; the Vyper
NoxShieldPool ABI differs and is aligned separately); entries on a slot
with none or exempt are not compared. The test also holds
`settle_proto/src/delivered_log.rs` `Delivered(bytes32,bytes32)`, its
order id indexed, to `NoxChunkEscrow`; `settle_proto/src/registry_log.rs`
`Published` and `Withdrawn` (topic0 as pinned in `registry_topics.rs`, the
indexed parameters as the reader takes them) to `NoxListingRegistry`; and
the answers the wallet landed check reads
(`capsule_wallet_nonos/src/wallet/intent/landed.rs`), `releaseOf` four
words and `anchoredAt` as one `uint64`, to the two contracts. The
differences that remain:

| OS expects | Vyper set has | Where the OS uses it |
|---|---|---|
| `bond`, `setDeliveryAgent`, `requestUnbond`, `withdraw` (kinds 2 to 5); `bondOf`, `deliveryAgentOf`, `MIN_BOND` (views 30, 32, 33), all on the `PublisherBond` slot | absent from `NoxMachineBond` | the publisher bond of the Listing market (`capsule_wallet_nonos/src/wallet/publisher/market.rs`), offered only where the slot holds a Listing bond; the test lists these seven entries and requires them absent from `NoxMachineBond` |
| `seal(bytes32,bytes32,bytes[5])` 0x58df6d38 (kind 31) | `NoxProofBounty.seal(bytes32,bytes32,(bytes,bytes,bytes,bytes,bytes))`, the same calldata under another selector, and a fallback that serves 0x58df6d38: Vyper has no static array of `bytes` | `nonos_nox_work/src/sealed.rs`; the test requires the twin and the fallback |
| `claim(uint64,address)` 0x881a1ce0 (kind 20), `claimable(uint64,address)` and `amountPolicy()` (views 60, 61) on the Shield pool | `NoxShieldPool.claim(address,address)` 0x21c0b342 and `owed(address,address)` 0x28079e4a; no `amountPolicy` | the CLAIM and ORDER_STATUS of the meter, the start-up check of settle on the pool, the claim and recoverable read of `shield_core`; these follow the deployed Sepolia pool (Solidity) and are aligned separately |
| `shield_core` other pool calls (`betaRefund`, `betaRefundable`, `commitRoot`, deposits and settlement) and the `AmountPolicy` of the pool (views 70 to 75); `nonos_nox_config` `SHIELD_EVENTS` | `NoxShieldPool` has `settle(bytes,bytes,address)`, `spent`, `root`, `count`, one event `Transfer(uint256,bytes32)` and no policy | `shield_core`, `capsule_shield`, the ORDER_NEW of the meter; those of the Sepolia pool, as above |

Selectors are reproduced by `vyper -f method_identifiers
nox/vyper/src/<Contract>.vy` and `cast sig "<signature>"`; events by
`vyper -f abi nox/vyper/src/<Contract>.vy`.

The `GRACE()` of the settlement and the
`eip712Domain()` of the settlement and of the bond are getters of the Vyper set: `GRACE` mirrors
`settle_channels.vy`, and each domain is the one `eip712_sig.vy` and
`bond_slash.vy` sign under (`nox/vyper/tests/test_domain_views.py`). The OS
reads no fee from the settlement: the fee is `FEE_DIVISOR` in
`fee_split.vy`, a tenth, and no OS code needs it. The bond has no
`UNBOND_DELAY()` or `escrow()`, so `capsule_nox_settle/src/chain/check.rs`
reads neither; it checks the settlement and the bond by their domains.
Against the Vyper set every work contract still fails the token flags
above.

## Constants

Each figure in [`os-features.md`](os-features.md) is a constant of the Vyper set.

| Constant | Value | Command |
|---|---|---|
| `EXIT_DELAY`, `WARMUP`, `GENESIS_PERIOD` | 21, 7 and 180 days | `grep -n "^EXIT_DELAY\|^WARMUP\|^GENESIS_PERIOD" nox/vyper/src/bond_state.vy` |
| bond clients, genesis releases | at most 4 each, the registry being the first client | `grep -n "^MAX_" nox/vyper/src/bond_state.vy` |
| `seatLock()` | minimum bond / 10 | `grep -n -A5 "def seatLock" nox/vyper/src/NoxMachineBond.vy` |
| fee and split | amount / 10; team 3/10, creators 1/5, work the rest | `sed -n "/^FEE_DIVISOR/p;/^def parts/,/^$/p" nox/vyper/src/fee_split.vy` |
| `EPOCH` | 604,800 s | `grep -n "^EPOCH" nox/vyper/src/settle_ledger.vy` |
| `GRACE`, `MAX_BATCH` | 86,400 s, 64 vouchers | `grep -n "^GRACE\|^MAX_BATCH" nox/vyper/src/settle_channels.vy` |
| `DELIVERY_WINDOW` | 259,200 s | `grep -n "^DELIVERY_WINDOW" nox/vyper/src/settle_orders.vy` |
| `MAX_CLAIMS`, `REVEAL_MIN` | 8, 86,400 s | `grep -n "^MAX_CLAIMS\|^REVEAL_MIN" nox/vyper/src/settle_bounties.vy` |
| `SIZE`, `MAJORITY`, `APPEAL_WINDOW`, `APPEAL_SEATS`, `MAX_CLIENTS` | 5, 3, 172,800 s, 5, 4 | `grep -n "^SIZE\|^MAJORITY\|^APPEAL\|^MAX_CLIENTS" nox/vyper/src/jury_state.vy` |
| `WINDOW`, `QUORUM`, `MAX_ATTESTERS` | 7 days, 3, 9 | `grep -n "^WINDOW\|^QUORUM\|^MAX_ATTESTERS" nox/vyper/src/registry_state.vy` |
| `PROOF_MAX`, `UNIT` | 16,384 bytes, 10**9 base units | `grep -n "^PROOF_MAX" nox/vyper/src/NoxShieldPool.vy; grep -n "^UNIT" nox/vyper/src/shield_record.vy` |
| escrow `MAX_DELIVERY`, `DISPUTE_WINDOW` | 604,800 s, 259,200 s, as `nonos_nox_config/src/escrow.rs` | `grep -n "^MAX_DELIVERY_S\|^DISPUTE_WINDOW_S" nox/vyper/src/NoxChunkEscrow.vy` |
| escrow chunk, Merkle path | 1024 bytes, at most 40 nodes | `grep -n "^CHUNK\|^MAX_DEPTH" nox/vyper/src/escrow_chunk.vy` |
| proof bounty `SUBJECT_PROOF`, `MAX_CLAIMS`, `MIN_REVEAL`, `SEAL_FAILED_BIT`, `WRAP_LEN` | 5, 8, 86,400 s, 7, 80 bytes | `grep -n "^SUBJECT_PROOF\|^MAX_CLAIMS\|^MIN_REVEAL\|^SEAL_FAILED_BIT\|^WRAP_LEN" nox/vyper/src/proof_state.vy` |
| `PROVABLE_BITS`, `FUNDS_THRESHOLD_BITS` | 78, 100 | `grep -n "BITS: public" nox/vyper/src/NoxV4Verifier.vy` |
| listing registry `MAX_URI` | 256 bytes, the `MAX_URL` of settle_proto | `grep -n "^MAX_URI" nox/vyper/src/NoxListingRegistry.vy; grep -n "MAX_URL" userland/settle_proto/src/fetch/form.rs` |
| proof anchor `RELEASE_PROOF` | 1 | `grep -n "^RELEASE_PROOF" nox/vyper/src/NoxProofAnchor.vy` |
