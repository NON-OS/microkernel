# shield_fuzz_proofs

A proof crate that runs the fuzzing rounds of [shield_core](../shield_core/README.md) as ordinary
tests: seeded, bounded rounds over the readers of what a server or the chain sends (replies, batches,
the open of a note, ABI words, and the swap, lander and rewards readers), so the `fuzzing` feature is
built and exercised by a check and cannot rot ([`Cargo.toml:4`](Cargo.toml#L4 "fuzzing")). It is not a
cargo-fuzz directory: it holds no libFuzzer target.

## What it holds

| File | Role |
|---|---|
| [`Cargo.toml`](Cargo.toml#L18 "nonos_shield_core") | Depends on `nonos_shield_core` as `nox_shield_core` with the `fuzzing` feature. |
| [`src/lib.rs`](src/lib.rs#L5 "fuzz") | Re-exports the `fuzz` module of shield_core; the rounds live beside the readers they reach. |
| [`tests/rounds.rs`](tests/rounds.rs#L7 "SEEDS") | Runs every round set from six seeds: 1, 2, 3, `0x5eed`, `0xdead_beef` and `u64::MAX`. |

The rounds live in `userland/shield_core/src/fuzz/`, built only under the `fuzzing` feature
([`mod.rs:4`](../shield_core/src/fuzz/mod.rs#L4 "fuzzing"),
[`userland/shield_core/Cargo.toml:55`](../shield_core/Cargo.toml#L55 "fuzzing")), and draw their bytes from a xorshift
stream of the seed ([`rng.rs:2`](../shield_core/src/fuzz/rng.rs#L2 "xorshift")).

## What it proves

Each test asserts that every round of a set passes; a round asserts the promise of its reader, and a
failure names the seed that replays it ([`rounds.rs:2`](tests/rounds.rs#L2 "seed")).

| Test | Rounds a seed | Property |
|---|---|---|
| [`replies_are_read_whole_or_refused`](tests/rounds.rs#L12 "reply_rounds") | 300 | JSON-RPC reply readers, fed noise and near misses, read a reply whole or refuse it. |
| [`a_batch_holds_its_slots`](tests/rounds.rs#L19 "batch_rounds") | 200 | A batch reply with ids at, below and past the slots asked for, repeated or missing, stays inside its slots. |
| [`a_note_opens_only_whole_and_untouched`](tests/rounds.rs#L26 "note_rounds") | 40 | A note opens only when whole and untouched. |
| [`an_abi_word_decodes_strictly`](tests/rounds.rs#L33 "word_rounds") | 2000 | An ABI word decodes strictly. |
| [`the_swap_lander_and_rewards_readers_take_any_reply`](tests/rounds.rs#L40 "hook_rounds") | 200 | The readers of a swap market, lander replies and rewards link state, fed hostile replies and words of every length, take any reply. |

## Run it

```
cargo test --manifest-path userland/shield_fuzz_proofs/Cargo.toml
```

`ci-proofs-all` builds and tests every proof crate it finds by name, this one included
([`ci-proofs-all.yml:3`](../../.github/workflows/ci-proofs-all.yml#L3 "proof crate")). It is absent
from `fuzz/targets.json`, which lists only the `[[bin]]` targets of `*/fuzz/Cargo.toml`
([`fuzz_targets.py:41`](../../nonos-ci/fuzz_targets.py#L41 "fuzz/Cargo.toml")). Not run here on
2026-12-14: the build needs `k256`, which was not in the offline cargo cache.

## Limits

- A fixed number of rounds from six seeds, not a coverage-guided search; readers of shield_core
  outside the five round sets are not exercised here.
