# What the OS needs on chain: ABI differences

Where the ABI the OS calls differs from the Vyper contracts.

## OS and Vyper ABI differences

The Vyper set is the source of truth, and the OS tables follow it.
`nox/vyper/tests/test_os_abi.py`, part of [`nox/vyper/tools/run_tests.sh`](../../nox/vyper/tools/run_tests.sh) (which runs every `tests/test_*.py`, [run_tests.sh](../../nox/vyper/tools/run_tests.sh#L18 "tests")), compiles
the set with the pinned vyper and fails when an entry of `kinds.rs`,
`views.rs` or `market/topics.rs` has no function or event of the same
signature, selector, argument forms and indexed parameters in the contract
its slot names ([test_every_kind_is_a_call_its_contract_has](../../nox/vyper/tests/test_os_abi.py#L216 "test_every_kind_is_a_call_its_contract_has")). Each config slot is served by a contract of the set
(`Settlement`, `PublisherBond`, `Jury`, `ReleaseRegistry`, `Escrow` by
`NoxChunkEscrow`, `ProofBounty` by `NoxProofBounty`, `ListingRegistry` by
`NoxListingRegistry`, `ProofAnchor` by `NoxProofAnchor`, `TpmChallenge` by `NoxTpmChallenge`; [SERVED](../../nox/vyper/tests/test_os_abi.py#L38 "SERVED")), has none
(`NoxToken`, `AmountPolicy`; [NO_SOURCE](../../nox/vyper/tests/test_os_abi.py#L56 "NO_SOURCE")), or is
exempt ([EXEMPT](../../nox/vyper/tests/test_os_abi.py#L50 "EXEMPT"); `ShieldPool`: the deployed Sepolia pool, Solidity; the Vyper
NoxShieldPool ABI differs and is aligned separately); entries on a slot
with none or exempt are not compared. The test also holds
`settle_proto/src/delivered_log.rs` `Delivered(bytes32,bytes32)` ([`userland/settle_proto/src/delivered_log.rs:24`](../../userland/settle_proto/src/delivered_log.rs#L24 "DELIVERED")), its
order id indexed, to `NoxChunkEscrow`; `settle_proto/src/registry_log.rs`
`Published` and `Withdrawn` (topic0 as pinned in `registry_topics.rs`, the
indexed parameters as the reader takes them) to `NoxListingRegistry` ([test_the_registrys_logs_are_what_settle_reads](../../nox/vyper/tests/test_os_abi.py#L281 "test_the_registrys_logs_are_what_settle_reads")); and
the answers the wallet landed check reads
(`capsule_wallet_nonos/src/wallet/intent/landed.rs`), `releaseOf` four
words and `anchoredAt` as one `uint64`, to the two contracts ([test_the_landed_views_answer_the_words_the_wallet_reads](../../nox/vyper/tests/test_os_abi.py#L299 "test_the_landed_views_answer_the_words_the_wallet_reads")). The
differences that remain:

| OS expects | Vyper set has | Where the OS uses it |
|---|---|---|
| `bond`, `setDeliveryAgent`, `requestUnbond`, `withdraw` (kinds 2 to 5); `bondOf`, `deliveryAgentOf`, `MIN_BOND` (views 30, 32, 33), all on the `PublisherBond` slot | absent from `NoxMachineBond` | the publisher bond of the Listing market (`capsule_wallet_nonos/src/wallet/publisher/market.rs`), offered only where the slot holds a Listing bond; the test lists these seven entries and requires them absent from `NoxMachineBond` ([LISTING_BOND_KINDS](../../nox/vyper/tests/test_os_abi.py#L68 "LISTING_BOND_KINDS"), [test_the_listing_bonds_entries_are_not_the_machine_bonds](../../nox/vyper/tests/test_os_abi.py#L312 "test_the_listing_bonds_entries_are_not_the_machine_bonds")) |
| `seal(bytes32,bytes32,bytes[5])` 0x58df6d38 (kind 31) | `NoxProofBounty.seal(bytes32,bytes32,(bytes,bytes,bytes,bytes,bytes))`, the same calldata under another selector, and a fallback that serves 0x58df6d38 ([SEAL_BYTES5](../../nox/vyper/src/NoxProofBounty.vy#L89 "SEAL_BYTES5"), [__default__](../../nox/vyper/src/NoxProofBounty.vy#L107 "__default__")): Vyper has no static array of `bytes` | `nonos_nox_work/src/sealed.rs`; the test requires the twin and the fallback ([DISPATCHED](../../nox/vyper/tests/test_os_abi.py#L62 "DISPATCHED")) |
| `claim(uint64,address)` 0x881a1ce0 (kind 20), `claimable(uint64,address)` and `amountPolicy()` (views 60, 61) on the Shield pool | `NoxShieldPool.claim(address,address)` 0x21c0b342 ([claim](../../nox/vyper/src/NoxShieldPool.vy#L127 "claim")) and `owed(address,address)` 0x28079e4a ([exported](../../nox/vyper/src/NoxShieldPool.vy#L25 "owed")); no `amountPolicy` | the CLAIM and ORDER_STATUS of the meter, the start-up check of settle on the pool, the claim and recoverable read of `shield_core`; these follow the deployed Sepolia pool (Solidity) and are aligned separately |
| `shield_core` other pool calls (`betaRefund`, `betaRefundable`, `commitRoot`, deposits and settlement) and the `AmountPolicy` of the pool (views 70 to 75); `nonos_nox_config` `SHIELD_EVENTS` ([`userland/nonos_nox_config/src/shield_events.rs:39`](../../userland/nonos_nox_config/src/shield_events.rs#L39 "SHIELD_EVENTS")) | `NoxShieldPool` has `settle(bytes,bytes,address)` ([settle](../../nox/vyper/src/NoxShieldPool.vy#L59 "settle")), `spent`, `root`, `count`, one event `Transfer(uint256,bytes32)` ([Transfer](../../nox/vyper/src/NoxShieldPool.vy#L35 "Transfer")) and no policy | `shield_core`, `capsule_shield`, the ORDER_NEW of the meter; those of the Sepolia pool, as above |

Selectors are reproduced by `vyper -f method_identifiers
nox/vyper/src/<Contract>.vy` and `cast sig "<signature>"`; events by
`vyper -f abi nox/vyper/src/<Contract>.vy`.

The `GRACE()` of the settlement and the
`eip712Domain()` of the settlement and of the bond are getters of the Vyper set: `GRACE` mirrors
`settle_channels.vy` ([GRACE](../../nox/vyper/src/settle_channels.vy#L22 "GRACE")), and each domain is the one `eip712_sig.vy` and
`bond_slash.vy` sign under (`nox/vyper/tests/test_domain_views.py`, [settlement](../../nox/vyper/tests/test_domain_views.py#L59 "test_the_settlements_domain_is_the_one_vouchers_are_signed_under"), [bond](../../nox/vyper/tests/test_domain_views.py#L80 "test_the_bonds_domain_is_the_one_statements_are_signed_under")). The OS
reads no fee from the settlement: the fee is `FEE_DIVISOR` in
`fee_split.vy`, a tenth ([fee_split.vy](../../nox/vyper/src/fee_split.vy#L16 "FEE_DIVISOR")), and no OS code needs it. The bond has no
`UNBOND_DELAY()` or `escrow()`, so `capsule_nox_settle/src/chain/check.rs`
reads neither ([check.rs](../../userland/capsule_nox_settle/src/chain/check.rs#L24 "UNBOND_DELAY")); it checks the settlement and the bond by their domains.
Against the Vyper set every work contract still fails the token flags
of [Token reads after the final upgrade](os-contracts.md#token-reads-after-the-final-upgrade).
