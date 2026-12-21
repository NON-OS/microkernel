# Private transfers: no one needed

[Private NOX transfers](../private-transfers.md) · why no relayer, operator,
server or other user is ever required, and the test that shows each.

**No role.** The only state-changing entries of the pool are `settle` and
`claim`, and either works from any account: no caller is checked against a
stored address, there is no keeper, oracle, guardian, pause, setter or
upgrade path, and nothing it holds can change after deployment
(`tests/test_shield_trust.py`, [`test_only_settle_and_claim_change_state`](../../../nox/vyper/tests/test_shield_trust.py#L28 "test_only_settle_and_claim_change_state"),
[`test_no_entry_is_restricted_to_a_caller`](../../../nox/vyper/tests/test_shield_trust.py#L37 "test_no_entry_is_restricted_to_a_caller"); [`nox/vyper/tools/check_no_privilege.py`](../../../nox/vyper/tools/check_no_privilege.py#L138 "findings")).

**No server.** The wallet builds the proof of the transfer on the machine of the user and sends the transaction itself, from any account, to any Ethereum
node. No prover service, relayer, bundler, indexer or coordinator is in the
path, and none can be required later: the contract accepts a transfer from
anyone who holds its proof, and nothing else ([`settle`](../../../nox/vyper/src/NoxShieldPool.vy#L59 "settle")).

**No other user.** One account alone, with every other user gone, deposits
ETH and NOX, transfers, withdraws and claims; the root window moves only
with its own transfers, so it never strands it
(`tests/test_shield_trust.py`, [`test_one_user_alone`](../../../nox/vyper/tests/test_shield_trust.py#L43 "test_one_user_alone")).

**Everything from chain data.** A wallet holding only an Ethereum node
rebuilds the whole history of the pool: it reads each `Transfer` event, fetches
the calldata of that transaction, checks the record against the hash the event
carries, and from the records rebuilds the Poseidon2 note tree itself, with
every root equal to those of the pool, the count, the spent nullifiers and every
note ciphertext. Run on a local node from a fresh start
(`tests/test_shield_fork.py`, [`test_fresh_sync_from_chain_data_alone`](../../../nox/vyper/tests/test_shield_fork.py#L100 "test_fresh_sync_from_chain_data_alone")), and
on the local EVM (`tests/test_shield_trust.py`,
[`test_honest_roots_rebuild_from_the_records_alone`](../../../nox/vyper/tests/test_shield_trust.py#L70 "test_honest_roots_rebuild_from_the_records_alone")), with NON-OS/STARKs'
Poseidon2 reference (`tests/shield_poseidon.py`).

**What the network still sees** is set out in [privacy](privacy.md): the
account that sends, and its network address unless it sends over Tor or
Nym.
