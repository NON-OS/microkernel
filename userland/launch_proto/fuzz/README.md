# launch_proto fuzz

A cargo-fuzz target for the desktop launch wire format in [launch_proto](../README.md): the list
and launch messages a launcher and the desktop send each other
([`Cargo.toml:31`](Cargo.toml#L31 "nonos_launch_proto")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`launch_wire`](fuzz_targets/launch_wire.rs#L56 "fuzz_target!(") | Nothing panics; any message a reader takes, its writer makes again byte for byte, and a list written from any entries reads back as the entries the writer took. | nightly ([list](../../../fuzz/targets.json)) |

## How it works

The first input byte picks a message and the rest is its body:

- a launch request is taken only as a label of 1 to `LABEL_MAX` printable bytes;
- a launch reply that [`read_launch_reply`](../src/launch.rs#L50 "pub fn read_launch_reply") takes
  is written again by `write_launch_reply` to the same bytes
  ([`launch_wire.rs:69`](fuzz_targets/launch_wire.rs#L69 "assert_eq!(&out[..n], b)"));
- a list request is empty or one generation that is not 0;
- a list reply that [`read_list_reply`](../src/list_reply.rs#L49 "pub fn read_list_reply") takes,
  unchanged or with entries, is written again to the same bytes
  ([`launch_wire.rs:36`](fuzz_targets/launch_wire.rs#L36 "assert_eq!(&out[..n], b)"));
- entries cut from the input go through `ListWriter`, and the reply it finishes reads back as
  the entries it took ([`launch_wire.rs:53`](fuzz_targets/launch_wire.rs#L53 "back.entries()")).

## Limits

- The launcher and desktop that act on these messages are not fuzzed here.
- No seed script and no committed corpus. `.gitignore` keeps `corpus/` out of the tree.

## Check it yourself

Needs cargo-fuzz and the nightly that [`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel")
pins:

```
cd userland/launch_proto/fuzz
cargo +nightly-2026-01-16 fuzz run launch_wire -- -max_total_time=1800
```
