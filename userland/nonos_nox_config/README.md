# nonos_nox_config

Every chain constant the OS builds against, in one `no_std` crate with no
dependencies. It covers:
- chain ids;
- contract addresses;
- the EIP-712 domains;
- the type strings and typehashes of every struct the OS signs;
- the tags at the head of every derived id;
- the price units.

the project is redeploying the marketplace contracts from scratch, so no other
crate may name their addresses or a typehash, and a redeploy of them changes
this crate and nothing else. The keyring typed-data table
(`server/typed/`, op 30) reads each struct, its domain and its verifying
contract on each chain from here, so a deployed address reaches its signatures
with no change there. The copies listed under Known copies are of contracts
the redeploy does not touch: NOX, the staking proxy, Shield and the retired
receipt settlement.

## What it holds

- `MAINNET` (1) and `SEPOLIA` (11155111). These are the only chains a lookup
  resolves.
- `Deployment` per chain, with these contracts:
  - NOX token. Mainnet uses the live V3_1 token (since block 25,960,151):
    fees up to 300 bps that the Safe can change, skipped when either side is
    fee exempt, a blacklist, EIP-2612 permit under domain "NONOS" (no op-30
    entry uses it), and a revert on any zero-amount transfer between two
    non-exempt addresses. Sepolia uses the test of the wallet token.
  - Settlement, Escrow, PublisherBond, ListingRegistry, ProofAnchor, and
    the work contracts' Jury, which holds no funds. The PublisherBond
    label names the bond the OS signs under, NoxMachineBond
    (`abi/NOX_WORK_V1.md`), not the NoxPublisherBond of the retired suite.
  - ShieldPool: on mainnet the depth 26 pool the wallet pays through, its
    whole runtime pinned. On Sepolia the older pool of shield_core and its
    AmountPolicy, in a `devnet` build alone (`SEPOLIA_SHIELD`); a release
    has neither.
- Devnet (31337, a `devnet` build only): a local anvil fork of mainnet at
  block 26,578,595, brought up by `nox/vyper/tools/devnet.py`. It carries
  the forked mainnet NOX and the Vyper set, sent by the first local account
  from nonce 0 as `nox/vyper/tools/deploy_plan.py` plans it: NoxMachineBond
  in the PublisherBond slot, NoxWorkSettlement, NoxJury, NoxReleaseRegistry,
  NoxProofBounty, NoxChunkEscrow in the Escrow slot, NoxListingRegistry,
  NoxProofAnchor and NoxTpmChallenge, each with the block it was created in. ShieldPool and
  AmountPolicy stay empty: the plan deploys no shielded pool, and no Vyper
  contract is an amount policy. `tests/devnet.rs` holds each address.
- `forwarder_initcode_hash(chain_id)`: the `FORWARDER_INITCODE_HASH()` of
  NoxChunkEscrow on a chain, which deposit addresses are CREATE2 of. It is
  generated into `src/escrow_pins.rs` from the compiled set by
  `nox/vyper/tools/escrow_pins.py`, never typed in, and `--check` fails on
  any difference. Only the devnet has one, in a `devnet` build, and
  `tests/devnet.rs` recomputes it from the deployer and nonce. Every other
  chain answers None, so ORDER_NEW refuses its escrow orders.
- Each contract is `Deployed { address, block }`: `block` is where a log read
  starts. Mainnet NOX is the block of V3_1. Sepolia NOX is not
  recorded, so it is 0: unknown, and settle refuses log reads of it.
  `deployed()` answers both; `CONTRACTS` lists them in the order settle checks.
- Every address is an `Option`. An undeployed contract is `None`, and
  `address()` answers `NotDeployed`, never a zero address. Today every new
  contract is `None`, so every caller fails closed until the project deploys.
- Domains: `SETTLEMENT`, `ESCROW`, `BOND` and `LISTING`, all version "1".
  - `domain_words` gives the 160 bytes the domain separator hashes.
  - `domain_answer_matches` says whether a contract ERC-5267
    eip712Domain() return is exactly that domain, at that chain and address.
  - The crate holds no keccak. The keyring and the capsules hash those bytes
    with the kernel keccak, and host tools with their own.
- Typed structs: `VOUCHER`, `PUBLISHER_BINDING`, `RELEASE_ATTEST` and
  `STATEMENT`, the last being what a bonded machine signs for the work
  contracts (`abi/NOX_WORK_V1.md`), with its five kinds. They are listed in
  `TYPED` in the order of the table of the keyring.
- Tags: `CHANNEL_TAG`, `ORDER_TAG`, `BOND_TAG`, `LISTING_TAG`, `RELEASE_TAG`
  and `REFUND_TAG`, plus the work contracts' `MACHINE_TAG`,
  `QUOTE_TAG`, `IMAGE_TAG`, `BOUNTY_TAG`, `VAULT_TAG` and `JURY_TAG`. Each is
  the keccak256 of `NONOS.nox.<x>.v1` and is used as the first word inside
  `abi.encode` of its id or commitment.
- Units: install, proof, call, second and byte.
- Gas limits for what the OS encodes itself: `APPROVE_GAS` 60000,
  `OPEN_GAS` 200000, `TOPUP_GAS` and `CLOSE_GAS` 120000, and
  `SETTLE_GAS_MAX` 3000000, the most one settle() is signed for.
- The fee caps the OS signs under: `MAX_FEE_PER_GAS` 1000 gwei and
  `MAX_PRIORITY_FEE_PER_GAS` 10 gwei.

## Known copies

New code reads its chain constants from here. These older copies stay where
they are, and each must match this crate where they overlap:
- the keyring: `server/wallet_rail/addresses.rs` (NOX) and
  `server/eip1559/consts.rs` (NOX, the retired receipt settlement address, the
  approve, stake and transfer selectors, and the staking proxy);
- the wallet: `wallet/nox/constants.rs` (NOX, the staking proxy),
  `wallet/chain.rs` (each chain NOX), and
  `wallet/screen/shield/consts.rs` (Sepolia Shield pool, verifier,
  registry, policy and NOX). The NOX address of the wallet moves here in B7;
- shield_core: its pool and asset constants (`net/asset.rs`,
  `evm/network.rs`), which are upstream and kept verbatim.

## Tests

31 host tests in `tests/`. `sha3` is a dev-dependency only, so every pinned
hash is recomputed independently of the constant it checks:
- typehashes from their type strings;
- name hashes from their names;
- tags and units from their labels;
- the domain encoding against the Ether Mail separator from the EIP-712
  specification.

```sh
cd userland/nonos_nox_config
cargo test
cargo build --release -Zbuild-std=core --target ../x86_64-nonos-user.json
```
