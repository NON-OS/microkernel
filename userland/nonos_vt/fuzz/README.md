# nonos_vt fuzz

Cargo-fuzz targets for the terminal in [nonos_vt](../README.md): what a program writes to it, what
the user types and the links found in its text ([`Cargo.toml:31`](Cargo.toml#L31 "nonos_vt")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`vt_feed`](fuzz_targets/vt_feed.rs#L48 "fuzz_target!(") | Nothing panics; the screen keeps its size, the cursor stays on it, the history holds no more than its scrollback, and replies never pass `MAX_REPLY`. | nightly ([list](../../../fuzz/targets.json)) |
| [`vt_input`](fuzz_targets/vt_input.rs#L102 "fuzz_target!(") | Nothing panics; a paste holds no control byte but CR and tab inside its brackets, every key the encoder takes sends bytes, and every mouse report reads back to its cell. | nightly ([list](../../../fuzz/targets.json)) |
| [`vt_url`](fuzz_targets/vt_url.rs#L31 "fuzz_target!(") | Nothing panics; each link the finder returns lies inside the text after the one before, starts with a scheme it knows, holds only link characters and never ends on a stop or a comma. | nightly ([list](../../../fuzz/targets.json)) |
| [`vt_escapes`](fuzz_targets/vt_escapes.rs#L77 "fuzz_target!(") | Nothing panics; the terminal holds no more than [`CEILING`](fuzz_targets/vt_escapes.rs#L67 "CEILING") however long a sequence grows; the output draws the same fed whole or a byte at a time; and CAN then RIS give the screen of a fresh terminal. | nightly ([list](../../../fuzz/targets.json)) |

## How it works

The first three input bytes make a terminal with
[`Term::new`](../src/term/new.rs#L36 "pub fn new"): its columns, its rows and its scrollback. The
rest is a run of steps. Each step feeds a piece of output through
[`feed`](../src/term/feed.rs#L23 "pub fn feed"), resizes, scrolls the view, takes the replies, or
reads text back. After every step:

- a line on the screen is as wide as the screen
  ([`vt_feed.rs:39`](fuzz_targets/vt_feed.rs#L39 "width == cols")). A line in the history keeps
  only its text, so it is not held to the width;
- the history holds no more than the scrollback the terminal was made with
  ([`vt_feed.rs:44`](fuzz_targets/vt_feed.rs#L44 "history_len")).

The replies a program can ask for, such as a cursor report or a colour query, never pass
`MAX_REPLY` ([`vt_feed.rs:67`](fuzz_targets/vt_feed.rs#L67 "MAX_REPLY")).

## Limits

- `vt_input` sets the modes directly rather than through the sequences a program sends.
- Only `vt_escapes` has seeds: [`seed.py`](seed.py#L28 "escapes.txt") writes them from
  [`escapes.txt`](../tests/corpus/escapes.txt), the corpus the host tests in
  [`escapes.rs`](../tests/escapes.rs) and [`escapes_memory.rs`](../tests/escapes_memory.rs) read.
  The other targets start empty, and `.gitignore` keeps the corpus libFuzzer grows out of the tree.

## Check it yourself

Needs cargo-fuzz and the nightly that [`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel")
pins:

```
cd userland/nonos_vt/fuzz
cargo +nightly-2026-01-16 fuzz run vt_feed -- -max_total_time=1800
```
