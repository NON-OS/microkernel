# What the OS needs on chain

This page lists each on-chain record or payment the operating system
expects, the contract in `nox/vyper/src` that serves it, and what that
contract does with NOX. None of the contracts is deployed yet: the mainnet deployment the OS reads names no settlement, escrow or registry ([mainnet.rs](../../userland/nonos_nox_config/src/deploy/mainnet.rs#L51 "settlement")). This Vyper
set, planned for deployment by `nox/vyper/tools/deploy_plan.py` ([its docstring](../../nox/vyper/tools/deploy_plan.py#L5 "deployment")), is the only deployable
set; the Solidity contracts in `nox/package/contracts` are a test reference
for the differential fuzz and are never deployed. The contracts are
specified in `nox/vyper/docs/specification.md`, their trust in
`nox/vyper/docs/threat-model.md`, their money in `nox/vyper/docs/economics.md`,
and their interface to the OS in `abi/NOX_WORK_V1.md`,
`abi/NOX_WORK_V1_CALLS.md` and `abi/NOX_WORK_V1_SETTLE_CALLS.md`. Each OS feature and the contract that serves it
is listed in [`os-features.md`](os-features.md).

## Parts

- [OS and Vyper ABI differences](os-contracts-abi.md)

## The token

$NOX is the ERC-20 at `0x0a26c80Be4E060e688d7C23aDdB92cBb5D2C9eCA` ([mainnet.rs](../../userland/nonos_nox_config/src/deploy/mainnet.rs#L50 "nox_token")). Its
proxy runs the final implementation, with no upgrade path, blacklist, pause
or mint; its Safe can only lower the tax on the listed pair ([mainnet.rs](../../userland/nonos_nox_config/src/deploy/mainnet.rs#L42 "blacklist"), [Safe](../../userland/nonos_nox_config/src/deploy/mainnet.rs#L43 "Safe")). Transfers
between a wallet and a contract are untaxed, so every payment in
[`os-features.md`](os-features.md) arrives
whole, and `nox_flow.vy` refuses one that does not ([nox_flow.vy](../../nox/vyper/src/nox_flow.vy#L37 "fee charged")).

| Fact | Value | Command |
|---|---|---|
| Implementation | `0x961df76e76c4455fb7580A5E0330F03e4C07d409` ([final_token_pin.json](../../nox/vyper/tools/final_token_pin.json#L32 "address")) | `cast storage 0x0a26c80Be4E060e688d7C23aDdB92cBb5D2C9eCA 0x360894a13ba1a3210667c828492db98dca3e2076cc3735a920a3ca505d382bbc --rpc-url "$ETH_RPC_URL"` |
| Upgrade block | 26,574,147 ([final_token_pin.json](../../nox/vyper/tools/final_token_pin.json#L36 "upgrade_block")) | `jq .deployed.upgrade_block nox/vyper/tools/final_token_pin.json` |
| Version string | `NONOS_NOX_FINAL` ([final_token.rs](../../userland/nonos_nox_config/src/final_token.rs#L31 "NOX_FINAL_VERSION")) | `cast call 0x0a26c80Be4E060e688d7C23aDdB92cBb5D2C9eCA "noxVersion()(string)" --rpc-url "$ETH_RPC_URL"` |
| Buy and sell tax | 0 and 300 basis points (first two words; [mainnet.rs](../../userland/nonos_nox_config/src/deploy/mainnet.rs#L43 "sell tax")) | `cast call 0x0a26c80Be4E060e688d7C23aDdB92cBb5D2C9eCA "fees()(uint256,uint256,uint256,uint256,uint256,uint256,uint256)" --rpc-url "$ETH_RPC_URL"` |

## How the OS reaches the chain

Every OS call to a contract goes through two tables in
`userland/settle_proto/src`: `kinds.rs` (the calls the wallet and meter may
sign, by selector, [kinds.rs](../../userland/settle_proto/src/lib.rs#L44 "kinds")) and `views.rs` (the reads, by number, [views.rs](../../userland/settle_proto/src/lib.rs#L65 "views")). Addresses, EIP-712
domains, tags and price units are in `userland/nonos_nox_config`.
`capsule_nox_settle` reads and broadcasts over Nym or Tor and holds no key;
the wallet (`capsule_wallet_nonos`) and the meter (`capsule_payment`) sign
through the keyring. The wallet has two market modes
([market.rs](../../userland/capsule_wallet_nonos/src/wallet/publisher/market.rs#L27 "Market")): Work ([Work](../../userland/capsule_wallet_nonos/src/wallet/publisher/market.rs#L35 "Work")), served by the
work contracts, with release rows on a ListingRegistry, served by
`NoxListingRegistry`, bound to a bonded machine, and their anchors on a
ProofAnchor, served by `NoxProofAnchor`, where those slots are deployed;
and Listing ([Listing](../../userland/capsule_wallet_nonos/src/wallet/publisher/market.rs#L30 "Listing")), which calls an Escrow, served by `NoxChunkEscrow`, the same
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

## Constants

Each figure in [`os-features.md`](os-features.md) is a constant of the Vyper set.

| Constant | Value | Command |
|---|---|---|
| `EXIT_DELAY`, `WARMUP`, `GENESIS_PERIOD` | 21, 7 and 180 days [EXIT_DELAY](../../nox/vyper/src/bond_state.vy#L47 "EXIT_DELAY"), [WARMUP](../../nox/vyper/src/bond_state.vy#L49 "WARMUP"), [GENESIS_PERIOD](../../nox/vyper/src/bond_state.vy#L56 "GENESIS_PERIOD") | `grep -n "^EXIT_DELAY\|^WARMUP\|^GENESIS_PERIOD" nox/vyper/src/bond_state.vy` |
| bond clients, genesis releases | at most 4 each, the registry being the first client [MAX_CLIENTS](../../nox/vyper/src/bond_state.vy#L52 "MAX_CLIENTS"), [MAX_GENESIS](../../nox/vyper/src/bond_state.vy#L53 "MAX_GENESIS") | `grep -n "^MAX_" nox/vyper/src/bond_state.vy` |
| `seatLock()` | minimum bond / 10 [seatLock](../../nox/vyper/src/NoxMachineBond.vy#L329 "minBond") | `grep -n -A5 "def seatLock" nox/vyper/src/NoxMachineBond.vy` |
| fee and split | amount / 10; team 3/10, creators 1/5, work the rest [FEE_DIVISOR](../../nox/vyper/src/fee_split.vy#L16 "FEE_DIVISOR"), [parts](../../nox/vyper/src/fee_split.vy#L34 "parts") | `sed -n "/^FEE_DIVISOR/p;/^def parts/,/^$/p" nox/vyper/src/fee_split.vy` |
| `EPOCH` | 604,800 s [EPOCH](../../nox/vyper/src/settle_ledger.vy#L19 "EPOCH") | `grep -n "^EPOCH" nox/vyper/src/settle_ledger.vy` |
| `GRACE`, `MAX_BATCH` | 86,400 s, 64 vouchers [GRACE](../../nox/vyper/src/settle_channels.vy#L22 "GRACE"), [MAX_BATCH](../../nox/vyper/src/settle_channels.vy#L23 "MAX_BATCH") | `grep -n "^GRACE\|^MAX_BATCH" nox/vyper/src/settle_channels.vy` |
| `DELIVERY_WINDOW` | 259,200 s [DELIVERY_WINDOW](../../nox/vyper/src/settle_orders.vy#L21 "DELIVERY_WINDOW") | `grep -n "^DELIVERY_WINDOW" nox/vyper/src/settle_orders.vy` |
| `MAX_CLAIMS`, `REVEAL_MIN` | 8, 86,400 s [MAX_CLAIMS](../../nox/vyper/src/settle_bounties.vy#L28 "MAX_CLAIMS"), [REVEAL_MIN](../../nox/vyper/src/settle_bounties.vy#L29 "REVEAL_MIN") | `grep -n "^MAX_CLAIMS\|^REVEAL_MIN" nox/vyper/src/settle_bounties.vy` |
| `SIZE`, `MAJORITY`, `APPEAL_WINDOW`, `APPEAL_SEATS`, `MAX_CLIENTS` | 5, 3, 172,800 s, 5, 4 [jury_state.vy](../../nox/vyper/src/jury_state.vy#L17 "SIZE") to [APPEAL_SEATS](../../nox/vyper/src/jury_state.vy#L30 "APPEAL_SEATS") | `grep -n "^SIZE\|^MAJORITY\|^APPEAL\|^MAX_CLIENTS" nox/vyper/src/jury_state.vy` |
| `WINDOW`, `QUORUM`, `MAX_ATTESTERS` | 7 days, 3, 9 [registry_state.vy](../../nox/vyper/src/registry_state.vy#L20 "WINDOW") to [QUORUM](../../nox/vyper/src/registry_state.vy#L24 "QUORUM") | `grep -n "^WINDOW\|^QUORUM\|^MAX_ATTESTERS" nox/vyper/src/registry_state.vy` |
| `PROOF_MAX`, `UNIT` | 16,384 bytes, 10**9 base units [PROOF_MAX](../../nox/vyper/src/NoxShieldPool.vy#L39 "PROOF_MAX"), [UNIT](../../nox/vyper/src/shield_record.vy#L21 "UNIT") | `grep -n "^PROOF_MAX" nox/vyper/src/NoxShieldPool.vy; grep -n "^UNIT" nox/vyper/src/shield_record.vy` |
| escrow `MAX_DELIVERY`, `DISPUTE_WINDOW` | 604,800 s, 259,200 s, as `nonos_nox_config/src/escrow.rs` [MAX_DELIVERY_S](../../nox/vyper/src/NoxChunkEscrow.vy#L61 "MAX_DELIVERY_S"), [DISPUTE_WINDOW_S](../../nox/vyper/src/NoxChunkEscrow.vy#L63 "DISPUTE_WINDOW_S"); [escrow.rs](../../userland/nonos_nox_config/src/escrow.rs#L24 "MAX_DELIVERY") | `grep -n "^MAX_DELIVERY_S\|^DISPUTE_WINDOW_S" nox/vyper/src/NoxChunkEscrow.vy` |
| escrow chunk, Merkle path | 1024 bytes, at most 40 nodes [CHUNK](../../nox/vyper/src/escrow_chunk.vy#L20 "CHUNK"), [MAX_DEPTH](../../nox/vyper/src/escrow_chunk.vy#L24 "MAX_DEPTH") | `grep -n "^CHUNK\|^MAX_DEPTH" nox/vyper/src/escrow_chunk.vy` |
| proof bounty `SUBJECT_PROOF`, `MAX_CLAIMS`, `MIN_REVEAL`, `SEAL_FAILED_BIT`, `WRAP_LEN` | 5, 8, 86,400 s, 7, 80 bytes [proof_state.vy](../../nox/vyper/src/proof_state.vy#L20 "SUBJECT_PROOF") to [WRAP_LEN](../../nox/vyper/src/proof_state.vy#L30 "WRAP_LEN") | `grep -n "^SUBJECT_PROOF\|^MAX_CLAIMS\|^MIN_REVEAL\|^SEAL_FAILED_BIT\|^WRAP_LEN" nox/vyper/src/proof_state.vy` |
| `PROVABLE_BITS`, `FUNDS_THRESHOLD_BITS` | 78, 100 [PROVABLE_BITS](../../nox/vyper/src/NoxV4Verifier.vy#L33 "PROVABLE_BITS"), [FUNDS_THRESHOLD_BITS](../../nox/vyper/src/NoxV4Verifier.vy#L34 "FUNDS_THRESHOLD_BITS") | `grep -n "BITS: public" nox/vyper/src/NoxV4Verifier.vy` |
| listing registry `MAX_URI` | 256 bytes, the `MAX_URL` of settle_proto [MAX_URI](../../nox/vyper/src/NoxListingRegistry.vy#L34 "MAX_URI"), [MAX_URL](../../userland/settle_proto/src/fetch/form.rs#L33 "MAX_URL") | `grep -n "^MAX_URI" nox/vyper/src/NoxListingRegistry.vy; grep -n "MAX_URL" userland/settle_proto/src/fetch/form.rs` |
| proof anchor `RELEASE_PROOF` | 1 [RELEASE_PROOF](../../nox/vyper/src/NoxProofAnchor.vy#L19 "RELEASE_PROOF") | `grep -n "^RELEASE_PROOF" nox/vyper/src/NoxProofAnchor.vy` |
