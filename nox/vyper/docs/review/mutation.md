# Mutation runs over the money modules

Each run changes one operator or literal of a source at a time with
`nox/vyper/tools/mutate.py`, compiles every contract that imports it, and
runs the named test files until one fails. A mutant that does not compile
is invalid; one whose bytecode, without metadata, equals that of the
unmutated source is equivalent (dead code). Neither counts as caught.
The changes: each comparison flipped (`<` and `<=`, `>` and `>=`, `==`
and `!=`), `+` and `-` swapped, `//` turned into `*`, each integer literal
raised by one, `and` and `or` swapped, a `not` dropped.

Run on 2026-12-14 with Vyper 0.4.3 and titanoboa 0.2.8, from `nox/vyper`:

| Source | Compiled | Tests | Mutants | Invalid | Equivalent | Caught |
|---|---|---|---:|---:|---:|---:|
| `src/fee_split.vy` | NoxWorkSettlement, NoxChunkEscrow, ledger harness | `test_fee_split.py`, `test_ledger.py` | 10 | 0 | 1 | 9 of 9 |
| `src/settle_ledger.vy` | NoxWorkSettlement, NoxChunkEscrow, ledger harness | `test_ledger.py`, `test_escrow.py`, `test_ledger_invariant.py` | 37 | 4 | 0 | 33 of 33 |
| `src/escrow_chunk.vy` | NoxChunkEscrow | `test_escrow.py`, `test_escrow_invariant.py` | 12 | 0 | 0 | 11 of 12 |
| `src/eip712_sig.vy` | NoxWorkSettlement, eip712 harness | `test_eip712_bounds.py`, `test_channels.py`, `test_domain_views.py` | 17 | 4 | 1 | 12 of 12 |
| `src/channel_vouchers.vy` | NoxWorkSettlement | `test_channels.py` | 1 | 1 | 0 | none valid |

The equivalent and surviving mutants, each read by hand:

| Mutant | Why no test can fail on it |
|---|---|
| `fee_split.vy:29`, `//` to `*` in `fee_of` | no contract calls `fee_of`; the bytecode is unchanged |
| `eip712_sig.vy:34`, `Bytes[65]` to `Bytes[66]` | an internal bound every caller already meets; the bytecode is unchanged |
| `escrow_chunk.vy:40`, `<=` to `<` in `_root` | the two branches differ only when the node and its sibling differ; when equal both hash the same 64 bytes |

The first pass left six more mutants alive. Each now fails a test added for
it:

| Mutant | Test |
|---|---|
| `eip712_sig.vy:22`, `HALF_N` raised by one | `test_s_one_over_half_the_order_is_refused` |
| `eip712_sig.vy:41`, `s > HALF_N` to `>=` | `test_s_at_half_the_order_is_taken` |
| `escrow_chunk.vy:24`, `MAX_DEPTH` 40 to 41 | `test_a_proof_of_forty_levels_is_taken_and_of_forty_one_refused` |
| `escrow_chunk.vy:69`, `i * CHUNK < content_len` to `<=` | `test_the_chunk_index_ends_at_a_whole_chunk` |
| `settle_ledger.vy:59`, `cap_start <= cap_ceiling >> d` to `<` | `test_the_cap_at_a_doubling_that_meets_the_ceiling_halved` |
| `settle_ledger.vy:132`, `p.fee == 0` to `== 1` | `test_a_fee_of_a_few_wei_is_pooled_to_the_wei` |

The tool itself is held by `tests/test_mutate.py`; 9 of 9 changes to the
tool by hand fail it.

Open: `src/bond_reward.vy` and the other modules of the set.
