# NOX and the Agora

NOX is the contract set the Agora settles on: machine bonds, a work settlement, a jury of five bonded machines, a release registry, a proof bounty, a chunk escrow and a shielded pool, on the existing $NOX token. 0.9.4 adds the whole set in Vyper with a Solidity reference beside it, the OS side that reads it through pinned code, signed reviews, local listings from `nonos dev`, and the receipt chain the install gate checks. Every run below was on a local fork of Ethereum mainnet or a local devnet, as [privacy.md](../0.9.4/privacy.md) says: the Vyper set is not deployed on any network and has not been audited.

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    dev[nonos dev and the keyring]:::trusted
    market[capsule_market]:::ring3
    store[app.store card]:::ring3
    peers[city_agora over Nym]:::ring3
    settle[capsule_nox_settle]:::ring3
    work[nonos_nox_work]:::ring3
    gate[receipt install gate]:::trusted
    pins[nonos_nox_config pins]:::trusted
    set[NOX Vyper set on a fork]:::trusted
    refused[install refused]:::refused
    dev -->|one-entry index signed by the developer key| market
    peers -->|NRV1 reviews, bounded per peer| market
    market -->|listings, reviews, rebuilt or withdrawn| store
    market -->|view and PURCHASED reads| settle
    settle -->|runtime code and slot reads| pins
    settle -->|eth_call to two hosts, storage proofs| set
    work -->|jury step under a jury duty| set
    market -->|receipt and ELF digest| gate
    gate -->|a failed step| refused
    market -->|a claim a jury refuted| refused
    classDef ring0 fill:#e8eef8,stroke:#4a6fa5,color:#1f2328
    classDef ring3 fill:#eef5ea,stroke:#4f7f3a,color:#1f2328
    classDef trusted fill:#f1ecf8,stroke:#6a4fa5,color:#1f2328
    classDef refused fill:#f8ecec,stroke:#a54f4f,color:#1f2328,stroke-dasharray:4 3
```

## New in 0.9.4

### The Vyper contract set (`nox/vyper`)

- Thirteen contracts assembled from shared modules, with no owner, admin, pause, proxy, setter or `selfdestruct`; every parameter is fixed at deployment. The set holds $NOX and deploys no token of its own. [`nox/vyper/src/fee_split.vy:44`](../../../nox/vyper/src/fee_split.vy#L44 "split")
- Machine bonds: a machine registers with a TPM quote that must answer a block-bound challenge, checked by P-256 and a BLAKE3 binding with the kernel posture; anyone may challenge a TPM, and the network audits one machine TPM a day. [`nox/vyper/src/bond_admit.vy:111`](../../../nox/vyper/src/bond_admit.vy#L111 "register"), [`nox/vyper/src/bond_tpm.vy:98`](../../../nox/vyper/src/bond_tpm.vy#L98 "_check"), [`nox/vyper/src/tpm_challenges.vy:41`](../../../nox/vyper/src/tpm_challenges.vy#L41 "challenge"), [`nox/vyper/src/tpm_audit.vy:38`](../../../nox/vyper/src/tpm_audit.vy#L38 "audit")
- The jury: panels of five drawn from warmed bond by the RANDAO mix, proved by the block header, with commit-reveal votes and appeals. [`nox/vyper/src/jury_draw.vy:29`](../../../nox/vyper/src/jury_draw.vy#L29 "open"), [`nox/vyper/src/jury_votes.vy:29`](../../../nox/vyper/src/jury_votes.vy#L29 "commitVote")
- The work settlement sells listings outright or in escrow, with channels, disputes, bounties and fee pools. [`nox/vyper/src/settle_orders.vy:59`](../../../nox/vyper/src/settle_orders.vy#L59 "buy"), [`nox/vyper/src/settle_orders.vy:81`](../../../nox/vyper/src/settle_orders.vy#L81 "buyEscrowed")
- The release registry counts a release once attesters reproduce it, and a refuting jury withdraws it and slashes its attesters. [`nox/vyper/src/registry_anchors.vy:67`](../../../nox/vyper/src/registry_anchors.vy#L67 "attest"), [`nox/vyper/src/registry_challenges.vy:51`](../../../nox/vyper/src/registry_challenges.vy#L51 "challenge")
- The listing registry lets a bonded machine publish, update and withdraw a release; the chunk escrow sells encrypted packages with per-chunk disputes and refunds; the proof bounty pays sealed-test bounties the jury judges. [`nox/vyper/src/NoxListingRegistry.vy:100`](../../../nox/vyper/src/NoxListingRegistry.vy#L100 "publish"), [`nox/vyper/src/NoxChunkEscrow.vy:302`](../../../nox/vyper/src/NoxChunkEscrow.vy#L302 "dispute"), [`nox/vyper/src/NoxProofBounty.vy:125`](../../../nox/vyper/src/NoxProofBounty.vy#L125 "bountyOf")
- The tooling: a privilege check and a reentrancy check over every source, halmos over the compiled bytecode, a deploy plan that refuses any $NOX implementation but the pinned final one, and fork, devnet and autonomy suites. [`nox/vyper/tools/check_no_privilege.py:39`](../../../nox/vyper/tools/check_no_privilege.py#L39 "_static"), [`nox/vyper/tests/test_autonomy.py:90`](../../../nox/vyper/tests/test_autonomy.py#L90 "test_no_privileged_function_in_any_abi"), [`nox/vyper/tests/test_fork_market.py:166`](../../../nox/vyper/tests/test_fork_market.py#L166 "test_a_listing_is_bought_and_paid_on_a_mainnet_fork"), [`nox/vyper/tests/test_devnet_flows.py:54`](../../../nox/vyper/tests/test_devnet_flows.py#L54 "test_the_ten_flows_run_on_a_fresh_devnet")

### The Solidity reference (`nox/package`)

- Five Solidity contracts with their ABI and storage layout, kept only as the reference the Vyper set is fuzzed against side by side; there is no deploy script for them. [`nox/package/contracts/src/NoxJury.sol:15`](../../../nox/package/contracts/src/NoxJury.sol#L15 "NoxJury"), [`nox/vyper/tests/test_differential_jury.py:168`](../../../nox/vyper/tests/test_differential_jury.py#L168 "test_same_outcome_for_every_party")

### The OS side of NOX

- `nonos_nox_work` names the next juror step of a panel, signs it only under a jury duty the owner grants once, and picks the vote on a sealed-tests bounty from the opened vault and each revealed solution. [`userland/nonos_nox_work/src/jury_step.rs:58`](../../../userland/nonos_nox_work/src/jury_step.rs#L58 "step"), [`userland/nonos_nox_work/src/jury_duty.rs:55`](../../../userland/nonos_nox_work/src/jury_duty.rs#L55 "duty_allows"), [`userland/nonos_nox_work/src/jury_judge.rs:81`](../../../userland/nonos_nox_work/src/jury_judge.rs#L81 "judge")
- Each configured contract is pinned to its code: a read answers only when the runtime at the address is the pinned one, and $NOX is held to its final implementation by proxy slot and code hash. [`userland/nonos_nox_config/src/pin_check.rs:31`](../../../userland/nonos_nox_config/src/pin_check.rs#L31 "pin_matches"), [`userland/nonos_nox_config/src/final_token.rs:71`](../../../userland/nonos_nox_config/src/final_token.rs#L71 "nox_final_code_matches")
- `capsule_nox_settle` answers PURCHASED, the proof of a paid install, only when the order its event names is stored in the Settlement at the anchor with the same listing, buyer, price and hold, proven from storage, so no host can pass off an unpaid install. [`userland/capsule_nox_settle/src/chain/paid_order.rs:49`](../../../userland/capsule_nox_settle/src/chain/paid_order.rs#L49 "paid_order")
- `capsule_nox_settle` reads orderOf and credit of the escrow from storage proofs, not eth_call: every proof node must hash up to the state root of an anchor block, and the code at the escrow must hash to its pin. On mainnet the anchor is the execution block of a beacon head two thirds of the sync committee signed, followed from a checkpoint built into settle, so no RPC host is trusted for it; on the devnet it is the head two hosts confirm. This is tested on host with mainnet data; no booted image has read mainnet this way. [`userland/capsule_nox_settle/src/handlers/proven.rs:53`](../../../userland/capsule_nox_settle/src/handlers/proven.rs#L53 "proven_view"), [`userland/capsule_nox_settle/src/chain/anchor.rs:57`](../../../userland/capsule_nox_settle/src/chain/anchor.rs#L57 "MAINNET"), [`userland/nonos_beacon_light/src/store.rs:68`](../../../userland/nonos_beacon_light/src/store.rs#L68 "apply"), [`userland/nonos_beacon_light/src/bls.rs:33`](../../../userland/nonos_beacon_light/src/bls.rs#L33 "verify")
- The meter buys a paid install through the payment service, which gains BUY and OWNED. [`userland/payment_proto/src/ops.rs:58`](../../../userland/payment_proto/src/ops.rs#L58 "OP_BUY")
- `capsule_nox_probe`, on development images only, reads one view of each contract of the local chain through settle and prints one line per contract. [`userland/capsule_nox_probe/src/main.rs:44`](../../../userland/capsule_nox_probe/src/main.rs#L44 "_start")

### The Agora and the markets

- NRV1 reviews: a review of one release, bound to the install receipt of the machine that wrote it and signed by its review key, read whole or refused. [`userland/nonos_review/src/read.rs:32`](../../../userland/nonos_review/src/read.rs#L32 "read"), [`userland/capsule_market/src/reviews/writer.rs:42`](../../../userland/capsule_market/src/reviews/writer.rs#L42 "receipt")
- Reviews written here are kept on disk and carried to peer cities over Nym, each once, with a cap per peer and per hour from all peers. [`userland/city_agora/src/carry.rs:16`](../../../userland/city_agora/src/carry.rs#L16 "PER_PEER")
- `city_agora` meets other cities over Nym with no accounts and no servers: addresses, `NCTY` frames that fit one mixnet payload, and read-only visits. [`userland/city_agora/src/lib.rs:38`](../../../userland/city_agora/src/lib.rs#L38 "Agora")
- Local listings: `nonos_dev_listing` builds the listing of an app built with `nonos dev`, the keyring seals it with the developer key after approval on the kernel strip, and the market lists it beside the operator catalogue, never as signed by the operator. [`userland/nonos_dev_listing/src/seal.rs:76`](../../../userland/nonos_dev_listing/src/seal.rs#L76 "seal"), [`userland/capsule_market/src/server/handlers/publish_local.rs:29`](../../../userland/capsule_market/src/server/handlers/publish_local.rs#L29 "handle")
- Community listings without an operator: a release only its publisher signed passes the index signature gate when settle proves its NoxListingRegistry row from storage, and the validation gate when settle also proves that bonded machines reproduced its package, recomputing `reproduced` from the claim and the time of the verified block; the window then names the chain on both rows. Tested on host; the registries are deployed only on the local test chain, and no booted image has shown it yet. [`userland/capsule_market/src/install_ready/trust.rs:56`](../../../userland/capsule_market/src/install_ready/trust.rs#L56 "on_chain"), [`userland/capsule_market/src/work/listed.rs:102`](../../../userland/capsule_market/src/work/listed.rs#L102 "put_listed"), [`userland/capsule_nox_settle/src/chain/reproduced.rs:51`](../../../userland/capsule_nox_settle/src/chain/reproduced.rs#L51 "reproduced")
- Following a publisher: for each one-entry listing the market holds, it asks settle LISTING for the releases the registry logs name, fetches one only after its view 40 row is proven to hold its release hash, and adds it to the listing only when the fetched bytes give that hash and the listing key signed it. No operator and no fresh index are needed for a new release. A release followed is held until the next boot, when it is found again. Tested on host; no booted image has shown it yet. [`userland/capsule_market/src/follow/plan.rs:54`](../../../userland/capsule_market/src/follow/plan.rs#L54 "next"), [`userland/capsule_market/src/follow/take.rs:26`](../../../userland/capsule_market/src/follow/take.rs#L26 "checked"), [`userland/capsule_market/src/store/state/follow.rs:49`](../../../userland/capsule_market/src/store/state/follow.rs#L49 "follow_release")
- A developer key the person trusts from a desktop shell prompt vouches for its local index; every other install gate still applies. [`userland/capsule_market/src/store/state/trust.rs:53`](../../../userland/capsule_market/src/store/state/trust.rs#L53 "trust")
- The market reads whether a release was rebuilt elsewhere to its exact bytes from the release registry, and the card says so. [`userland/capsule_market/src/work/rebuilt.rs:56`](../../../userland/capsule_market/src/work/rebuilt.rs#L56 "rebuilt_release")
- The receipt chain NRC v1 and its offline checker; the install gate admits a receipt only when every step passes and its ELF is the one about to be installed. [`userland/nonos_receipt/src/chain.rs:42`](../../../userland/nonos_receipt/src/chain.rs#L42 "step"), [`userland/nonos_receipt_check/src/gate.rs:53`](../../../userland/nonos_receipt_check/src/gate.rs#L53 "admit")
- `world_record`: signed world records with both Ed25519 and ML-DSA-65 signatures, store rules, and range reconciliation between two machines. [`userland/world_record/src/verify.rs:29`](../../../userland/world_record/src/verify.rs#L29 "verify")

## Changed

- A release whose claim a jury refuted on the release registry is withdrawn: INSTALL_READY answers not ready for it. [`userland/capsule_market/src/install_ready/withdrawn.rs:27`](../../../userland/capsule_market/src/install_ready/withdrawn.rs#L27 "withdrawn")
- Settle reads the code of each named contract in the same batch as its views, and the wallet drafts nothing to a pinned contract unless its code matches. [`userland/capsule_nox_settle/src/chain/read_pins.rs:54`](../../../userland/capsule_nox_settle/src/chain/read_pins.rs#L54 "append"), [`userland/capsule_wallet_nonos/src/wallet/act/review_gate.rs:42`](../../../userland/capsule_wallet_nonos/src/wallet/act/review_gate.rs#L42 "gate_reads")
- The OS tables of kinds and contracts are held to the Vyper set, and the Solidity set has no deploy path. [`nox/vyper/tools/kinds_parity.py:62`](../../../nox/vyper/tools/kinds_parity.py#L62 "kind_rows")

## Status and limits

From [privacy.md](../0.9.4/privacy.md) and [0.9.4-gates.md](../0.9.4-gates.md):

| Row | Status |
|---|---|
| E-1, machine bonds with a TPM quote | open; on a mainnet fork at block 26,628,980 a swtpm 0.7.3 TPM registered and five jurors were answered; the registration from a booted image is open ([E-1](../0.9.4/privacy.md#e-1-machine-bonds)) |
| E-2, settlement | open |
| E-3, juries of five | contracts built; open on a booted image |
| E-4, paid installs and creator payouts | open |
| E-5, no privileged function; fee split 50/20/30 | open; 0 findings from both checks over all 67 sources |
| E-6, releases by reproduced builds | open |
| E-7, E-7a, anonymous STARK proofs | open; E-7a not started, so NOX claims no anonymity |
| E-8, fuzzing and symbolic checks | in progress |
| E-9, specification and threat model | written and reviewed |
| E-10, mainnet after two audits | open |
| E-11, no relayer | written and reviewed |
| E-12, the marketplace of proofs | on chain, on a fork of block 26,571,166; the wallet install on the fork open |
| E-13, contracts autonomous | open; the Vyper set has no mainnet addresses |
| E1, contract suites | built: 459 test functions, 19 symbolic checks |
| E8, receipts verify offline | open: a published receipt passes, quoted by a key not certified |
| DC-1 to DC-9 | open |
| SC-7, on-chain verifier soundness ([security.md](../0.9.4/security.md)) | open; the verifier releases no funds until it closes |

Not yet working: no contract of the Vyper set is deployed, nothing has been run from a booted image, `check_slash_three_covered` has no solver pass, and the quote of a bond is not yet made by the kernel.

## Check it yourself

From `nox/vyper`, as its README gives them:

```sh
python3 -I tools/check_no_privilege.py src/*.vy
python3 -I tools/check_reentrancy.py src/*.vy
tools/run_halmos.sh
tools/run_tests.sh pytest.log
```

From the root of the tree:

```sh
cargo test --manifest-path userland/nonos_nox_work/Cargo.toml
cargo test --manifest-path userland/nonos_review/Cargo.toml
cargo test --manifest-path userland/nonos_dev_listing/Cargo.toml
cargo test --manifest-path userland/city_agora/Cargo.toml
cargo test --manifest-path userland/nonos_nox_config/Cargo.toml
cargo test --manifest-path userland/market_proofs/Cargo.toml
cargo test --manifest-path userland/nonos_receipt_check/Cargo.toml
```
