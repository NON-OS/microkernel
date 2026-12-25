# usb_mic_proofs

Host proofs for the USB microphone driver ([capsule_driver_usb_mic](../capsule_driver_usb_mic/README.md)). Its modules are mounted at the paths the driver names them by, beside the device models of [usb_audio_proofs](../usb_audio_proofs/README.md) and the isochronous batch reader of the camera driver, which the microphone also mounts ([`lib.rs`](src/lib.rs#L2 "microphone")). The proofs cover the capture alternate in USB Audio 1.0 and 2.0 descriptors, the `MicrophoneCapture` gate, the capture ring and the NMIC framing. It is a test crate only.

## What it holds

The shipping source runs here unchanged, mounted with `#[path]`:

| Shipping source | Mounted at |
|---|---|
| `userland/capsule_driver_usb_mic` (5 files) | [`lib.rs:15`](src/lib.rs#L15 "frame"), [`lib.rs:17`](src/lib.rs#L17 "gate"), [`lib.rs:19`](src/lib.rs#L19 "ring") and 2 more |
| `userland/capsule_driver_uvc` (1 file) | [`lib.rs:9`](src/lib.rs#L9 "batch") |
| `userland/usb_audio_proofs` (2 files) | [`lib.rs:13`](src/lib.rs#L13 "devices"), [`lib.rs:24`](src/lib.rs#L24 "uac2") |

The crate adds its own model and tests:

| File | What it is |
|---|---|
| [`lib.rs`](src/lib.rs#L2 "microphone") | Mounts the driver, camera batch reader and audio device models; declares the sweeps and tests |
| [`mod.rs`](src/alt_sweep/mod.rs#L2 "alternates"), [`model.rs`](src/alt_sweep/model.rs#L2 "configuration"), [`model_alt.rs`](src/alt_sweep/model_alt.rs#L2 "alternate"), [`model_format.rs`](src/alt_sweep/model_format.rs#L2 "subframes") | The stream a host takes from a configuration, stated apart from the driver find, read and format |
| [`build.rs`](src/alt_sweep/build.rs#L2 "streaming"), [`encode.rs`](src/alt_sweep/encode.rs#L2 "descriptors"), [`want.rs`](src/alt_sweep/want.rs#L2 "alternate") | Seeded streaming alternates as stated and as encoded, and whether each plays or captures 48 kHz 16-bit PCM |
| [`lie.rs`](src/alt_sweep/lie.rs#L2 "alternates"), [`lies.rs`](src/alt_sweep/lies.rs#L2 "alternate"), [`encode_lie.rs`](src/alt_sweep/encode_lie.rs#L2 "descriptors") | One lie per function: a descriptor cut short, a rate count past what is held, another protocol, a bulk or feedback endpoint |
| [`mod.rs`](src/capture_sweep/mod.rs#L2 "isochronous"), [`build.rs`](src/capture_sweep/build.rs#L2 "unverified"), [`model.rs`](src/capture_sweep/model.rs#L2 "captured"), [`rng.rs`](src/capture_sweep/rng.rs#L2 "generator") | Seeded captured sound in isochronous batches, and what a sound host keeps of it, stated apart from `batch.rs` and `ring.rs` |
| [`lie.rs`](src/capture_sweep/lie.rs#L2 "batches"), [`lie_batch.rs`](src/capture_sweep/lie_batch.rs#L2 "packet"), [`lies.rs`](src/capture_sweep/lies.rs#L2 "capture") | One lie per run of batches, and the bytes it must cost |

## What it proves

- [`capture_tests.rs`](src/capture_tests.rs#L2 "alternate") (3 tests): the capture alternate is an IN endpoint with no OUT, one or two channels, in USB Audio 1.0 and 2.0, and never a playback clock feedback endpoint
- [`alt_sweep_tests.rs`](src/alt_sweep_tests.rs#L2 "function") (1 test): over seeded configurations, sound and with one alternate lying, the driver takes the stream the stated rule takes
- [`gate_tests.rs`](src/gate_tests.rs#L2 "MicrophoneCapture") (4 tests): nothing opens or starts without `MicrophoneCapture`, asked every time; one peer owns the stream; the NMIC framing
- [`ring_tests.rs`](src/ring_tests.rs#L2 "capture") (5 tests): the ring reads in whole frames, and a full ring loses its oldest whole frames and says how many bytes
- [`capture_sweep_tests.rs`](src/capture_sweep_tests.rs#L2 "Captured") (1 test): over seeded batches, every byte sent is kept, counted lost, or never seen, and a lie costs exactly what it must
- [`record_tests.rs`](src/record_tests.rs#L17 "recording") (1 test): ten minutes recorded through the driver's batch and ring, with the controller answering as driver.xhci0 does and the client on one busy core, reach the client whole: every frame once, in order, none lost
- [`short_frame_tests.rs`](src/short_frame_tests.rs#L2 "anywhere") (1 test): a request cut short anywhere in its header is refused, never read past

## Run it

```sh
cargo test --manifest-path userland/usb_mic_proofs/Cargo.toml
```

Run here on 2026-12-14 with `--offline` and a scratch `CARGO_TARGET_DIR`: 15 tests passed, none failed.
The nightly [ci-proofs-all](../../.github/workflows/ci-proofs-all.yml#L33 "nonos-proofs-all") run tests it with every other crate whose directory ends in `_proofs` ([discover.py](../../tools/nonos_proofs_affected/discover.py#L32 "_proofs")).

## Limits

- The descriptor and sound layouts in the sweeps are written from the USB Audio specifications as recalled, and the source marks them unverified ([`build.rs`](src/alt_sweep/build.rs#L2 "streaming")).
- No USB controller or microphone is involved; batches are built bytes handed to the batch reader.
- The indicator shown before capture is proved in [uvc_proofs](../uvc_proofs/), which covers both drivers.
