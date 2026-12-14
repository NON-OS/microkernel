# ac97_proofs

Host proofs for the ICH AC'97 audio driver, [`capsule_driver_ac97`](../capsule_driver_ac97/README.md). The driver files are the shipping source, mounted by `#[path]`; only the broker under them is a [stand-in](libc_shim/README.md), with port I/O answered by a model of the 82801AA controller and its STAC9700 codec ([`src/lib.rs:18`](src/lib.rs#L18 "shipping"), [`src/model/mod.rs:17`](src/model/mod.rs#L17 "82801AA")). The tests also drive the sink wire of the audio server itself, so driver and server are held to one encoding ([`src/lib.rs:44`](src/lib.rs#L44 "sink")). 35 tests pass.

## What it holds

| Path | Holds |
|---|---|
| [`src/lib.rs`](src/lib.rs) | the driver modules by path: codec, constants, discover, protocol, regs, say, wait |
| [`src/audio`](src/audio/mod.rs), [`src/engine`](src/engine/mod.rs), [`src/server`](src/server/mod.rs), [`src/setup`](src/setup/mod.rs) | more driver files by path, a few items made public for the tests |
| [`src/model/`](src/model/mod.rs) | controller model: codec registers, bus master reads and writes, PCM out box, engine |
| [`src/tests/`](src/tests/mod.rs) | the tests below, with `util.rs` and `feed.rs` helpers |
| [`libc_shim/`](libc_shim/README.md) | the `nonos_libc` stand-in |

The model follows QEMU: the codec comes out of reset muted with variable rate on at 22.05 kHz, so a driver that leaves it on plays at the wrong rate ([`src/model/codec.rs:18`](src/model/codec.rs#L18 "STAC9700")). An unknown bus master offset or width panics ([`src/model/nabm.rs:19`](src/model/nabm.rs#L19 "panics")).

## What it proves

| File | Property |
|---|---|
| [`bring_up.rs`](src/tests/bring_up.rs) | grants are taken in order; the link is cold reset with interrupts off; the codec comes up at 48 kHz, outputs muted ([`bring_up.rs:50`](src/tests/bring_up.rs#L50 "the_codec_comes_up_at_48k_with_every_output_muted")) |
| [`bring_up_list.rs`](src/tests/bring_up_list.rs) | the list walks four periods eight times; an engine left running by firmware is stopped before the reset ([`bring_up_list.rs:39`](src/tests/bring_up_list.rs#L39 "an_engine_firmware_left_running_is_stopped_before_the_link_is_reset")) |
| [`pure.rs`](src/tests/pure.rs), [`pure_bits.rs`](src/tests/pure_bits.rs) | only an ICH AC'97 with both windows in I/O space is taken; the grant ends at or below 4 GiB; descriptors name whole periods ([`pure_bits.rs:25`](src/tests/pure_bits.rs#L25 "a_grant_must_end_at_or_below_4_gib")) |
| [`dispatch.rs`](src/tests/dispatch.rs), [`dispatch_refuse.rs`](src/tests/dispatch_refuse.rs) | replies echo the header; payloads off `write` and writes outside the limits are refused; a full queue says again ([`dispatch.rs:55`](src/tests/dispatch.rs#L55 "a_full_queue_says_again_and_keeps_what_it_has")) |
| [`refusals.rs`](src/tests/refusals.rs) | every refusal gives back what was taken, newest first ([`refusals.rs:70`](src/tests/refusals.rs#L70 "a_refused_bus_master_window_gives_the_mixer_window_back")) |
| [`refusals_codec.rs`](src/tests/refusals_codec.rs), [`refusals_dma.rs`](src/tests/refusals_dma.rs) | no codec, a DAC that never powers up, a grant above 4 GiB or short: all given back ([`refusals_dma.rs:36`](src/tests/refusals_dma.rs#L36 "a_dma_grant_above_4_gib_or_short_is_given_back")) |
| [`stream.rs`](src/tests/stream.rs), [`stream_late.rs`](src/tests/stream_late.rs) | a stream plays its silence then exactly what was written; a late look restarts a halted engine; a dry queue is one underrun ([`stream.rs:27`](src/tests/stream.rs#L27 "a_stream_plays_its_silence_then_what_was_written")) |
| [`stream_stop.rs`](src/tests/stream_stop.rs) | stop mutes, then halts and empties the queue ([`stream_stop.rs:27`](src/tests/stream_stop.rs#L27 "stop_mutes_then_halts_and_empties_the_queue")) |
| [`wire.rs`](src/tests/wire.rs) | what the audio server builds is served, and the answers read back as it expects ([`wire.rs:26`](src/tests/wire.rs#L26 "the_server_s_writes_and_stream_control_are_served")) |

## Run it

```sh
cargo test --manifest-path userland/ac97_proofs/Cargo.toml
nix build .#checks.x86_64-linux.proofs-ac97_proofs -L
```

Run here on 2026-12-14 with `--offline --locked`: 35 passed, 0 failed. Every `*_proofs` directory with a lock file is a Nix lane ([`checks.nix:22`](../../tools/nix/checks.nix#L22 "proofDirs")).

## Limits

- The controller is a model of what QEMU presents, not real silicon; timing and analog output are not checked.
- The receive loop of the driver is not mounted, only dispatch, refill and stream ([`src/server/mod.rs:17`](src/server/mod.rs#L17 "receive")).
