# audio_proto fuzz

A cargo-fuzz target for the audio service wire format in [audio_proto](../README.md): the
volume, output status and tone messages a client and the audio service send each other
([`Cargo.toml:31`](Cargo.toml#L31 "nonos_audio_proto")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`audio_wire`](fuzz_targets/audio_wire.rs#L77 "fuzz_target!(") | Nothing panics; any volume or output status message a reader takes, its writer makes again, and every writer fills exactly its message or, short of room, writes nothing. | nightly ([list](../../../fuzz/targets.json)) |

## How it works

The first input byte picks a check, the next four are a request id, and the rest is a message:

- a volume payload is taken by
  [`read_volume_request`](../src/volume.rs#L81 "pub fn read_volume_request") exactly when it
  holds a level of at most `VOLUME_MAX` and a mute byte of 0 or 1
  ([`audio_wire.rs:28`](fuzz_targets/audio_wire.rs#L28 "assert_eq!(taken.is_some(), ok)")), and
  the request written from it reads back the same;
- a volume reply that [`read_volume_reply`](../src/volume.rs#L101 "pub fn read_volume_reply")
  takes is written again with the same status and volume; one it refuses names a status that is
  not `E_OK`;
- an output status reply that
  [`read_output_status`](../src/output.rs#L109 "pub fn read_output_status") takes is written
  again with the same code and flags, and every output code has a sentence and a short name;
- each writer, given 0 to 64 bytes of room, writes its whole message or nothing
  ([`audio_wire.rs:73`](fuzz_targets/audio_wire.rs#L73 "assert_eq!(wrote")).

## Limits

- PCM streams and the audio service itself are not fuzzed here.
- No seed script and no committed corpus. `.gitignore` keeps `corpus/` out of the tree.

## Check it yourself

Needs cargo-fuzz and the nightly that [`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel")
pins:

```
cd userland/audio_proto/fuzz
cargo +nightly-2026-01-16 fuzz run audio_wire -- -max_total_time=1800
```
