# uvc_proofs

Host proofs for `nonos_uvc`, the USB Video Class core that [capsule_driver_uvc](../capsule_driver_uvc/README.md) links, and for the pure parts of that driver, mounted at the paths it names them by: the camera wire, capture gate, indicator notice, format listing and batch payloads ([`lib.rs`](src/lib.rs#L16 "against")). The proofs cover a camera read from its configuration, probe and commit, the alternate a stream takes, and frames rebuilt from payloads within the capsule heap. It is a test crate only.

## What it holds

The shipping source runs here unchanged, mounted with `#[path]`:

| Shipping source | Mounted at |
|---|---|
| `userland/capsule_driver_uvc` (6 files) | [`lib.rs:23`](src/lib.rs#L23 "alt"), [`lib.rs:25`](src/lib.rs#L25 "batch"), [`lib.rs:27`](src/lib.rs#L27 "gate") and 3 more |

The crate adds its own model and tests:

| File | What it is |
|---|---|
| [`lib.rs`](src/lib.rs#L16 "against") | Mounts the driver files and declares the webcam, sweep and tests |
| [`webcam.rs`](src/webcam.rs#L16 "configuration") | A webcam configuration laid out as a real one: video control, then streaming with YUY2 and MJPEG formats |
| [`mod.rs`](src/payload_sweep/mod.rs#L17 "assembly"), [`model.rs`](src/payload_sweep/model.rs#L17 "assembler"), [`build.rs`](src/payload_sweep/build.rs#L17 "unverified"), [`rng.rs`](src/payload_sweep/rng.rs#L17 "generator") | Seeded payload streams built sound, and the frame assembly rule stated apart from `nonos_uvc` |
| [`lie.rs`](src/payload_sweep/lie.rs#L17 "stream"), [`lies.rs`](src/payload_sweep/lies.rs#L17 "payload"), [`frame_lie.rs`](src/payload_sweep/frame_lie.rs#L17 "stream"), [`liberty.rs`](src/payload_sweep/liberty.rs#L17 "liberties") | One lie told per stream, and the freedoms a sound camera has |

## What it proves

- [`camera_tests.rs`](src/camera_tests.rs#L16 "configuration"), [`hostile_tests.rs`](src/hostile_tests.rs#L2 "descriptors") (6 tests): interfaces, formats, frame sizes and alternates are read from the configuration; a frame of the other kind, index 0, or endpoints outside USB bounds are refused
- [`probe_tests.rs`](src/probe_tests.rs#L16 "controls"), [`bound_tests.rs`](src/bound_tests.rs#L2 "committed") (5 tests): probe and commit bytes, including the 26-byte UVC 1.0 answer; `dwMaxVideoFrameSize` believed only up to four bytes a pixel of a described frame
- [`alt_tests.rs`](src/alt_tests.rs#L2 "streaming") (2 tests): the streaming alternate and its endpoint are set as one step, so no bandwidth is held with nothing reading
- [`frame_tests.rs`](src/frame_tests.rs#L16 "payloads"), [`payload_sweep_tests.rs`](src/payload_sweep_tests.rs#L17 "assembly") (4 tests): frames are handed up whole once their end is seen and dropped when bad, cut short or past their bound; over seeded streams with one lie, exactly the frames the rule gives
- [`heap_tests.rs`](src/heap_tests.rs#L16 "capsule") (2 tests): a frame bound is held to the 16 MiB capsule heap with two buffers, so a 4K camera is refused at negotiation instead of aborting the driver
- [`gate_tests.rs`](src/gate_tests.rs#L16 "CameraCapture") (3 tests): no stream or listing without `CameraCapture`, asked at open and every start; one peer owns the stream
- [`indicator_tests.rs`](src/indicator_tests.rs#L16 "compositor"), [`shown_first_tests.rs`](src/shown_first_tests.rs#L16 "indicator") (5 tests): the compositor indicator must answer a whole NCMP reply with status 0 before START, in both the camera and microphone drivers, and is taken down again
- [`listing_tests.rs`](src/listing_tests.rs#L16 "collected"), [`short_frame_tests.rs`](src/short_frame_tests.rs#L2 "anywhere") (4 tests): the wire frames and `OP_OPEN` listing bytes; a request cut short anywhere in its header is refused
- [`fuzz`](fuzz/README.md): the descriptor walk, probe reader, frame bound and assembler under cargo-fuzz, on any bytes a camera could send

## Run it

```sh
cargo test --manifest-path userland/uvc_proofs/Cargo.toml
```

Run here on 2026-12-14 with `--offline` and a scratch `CARGO_TARGET_DIR`: 31 tests passed, none failed.
The nightly [ci-proofs-all](../../.github/workflows/ci-proofs-all.yml#L33 "nonos-proofs-all") run tests it with every other crate whose directory ends in `_proofs` ([discover.py](../../tools/nonos_proofs_affected/discover.py#L32 "_proofs")).

## Limits

- The webcam is a modelled configuration; no test here streams from a real camera.
- Isochronous scheduling in the host controller is not exercised; payloads arrive as built batches.
- Frame decoding (YUY2 or MJPEG to pixels) is outside this crate.
