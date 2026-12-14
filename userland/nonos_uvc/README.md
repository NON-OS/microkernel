# nonos_uvc

`nonos_uvc` is the USB Video Class without I/O: what a camera configuration says it can stream, the probe and commit controls that agree a stream, the alternate setting with room for it, and frames put back together from the payloads its endpoint carries ([`lib.rs:16`](src/lib.rs#L16 "Video")). The capsule `capsule_driver_uvc` brings the host wire and the capture gate; `uvc_proofs` holds the rules on the host (their `Cargo.toml`). A frame is handed up whole and once; one with an error, cut short, or past its bound is dropped ([`frame.rs:16`](src/frame.rs#L16 "Frames")).

## How it works

- [`camera`](src/walk.rs#L33 "camera") finds the video control interface (class 0Eh, subclass 01h) and the streaming interface (subclass 02h) with its uncompressed and MJPEG formats and frame sizes ([`desc.rs:17`](src/desc.rs#L17 "VS")).
- The host sets a 34-byte probe, reads back what the device will do, and commits it ([`probe.rs:16`](src/probe.rs#L16 "probe")).
- [`pick_alt`](src/alt.rs#L32 "pick_alt") takes the smallest alternate whose endpoint carries the payload the device asked for per service interval, so no unused bandwidth is held.
- [`frame_bound`](src/bound.rs#L47 "frame_bound") holds the device frame size to four bytes a pixel of the agreed frame and to what the driver heap can hold ([`bound.rs:18`](src/bound.rs#L18 "bound")); the [`Assembler`](src/frame.rs#L30 "Assembler") holds two buffers of that bound and no more.
- Payload headers carry FID, EOF and ERR bits ([`header.rs:16`](src/header.rs#L16 "header")).

## What it holds

| File | Holds |
|---|---|
| [`src/walk.rs`](src/walk.rs#L33 "camera"), `desc.rs`, `vs.rs`, `frames.rs` | the camera from its configuration |
| [`src/probe.rs`](src/probe.rs#L29 "Probe") | probe and commit controls |
| [`src/alt.rs`](src/alt.rs#L22 "Alt") | alternate setting choice |
| [`src/bound.rs`](src/bound.rs#L33 "Refused") | frame size bound and its refusals |
| [`src/header.rs`](src/header.rs#L25 "header"), [`src/frame.rs`](src/frame.rs#L23 "Payload"), `push.rs` | payloads into frames |

## Run it

```
cargo test --manifest-path userland/nonos_uvc/Cargo.toml
```

Run here on 2026-12-14: 0 tests in the crate itself; the properties are in `userland/uvc_proofs` (not run here). The crate declares a `kani` cfg in `Cargo.toml`.

## Limits

- Every layout is recalled from UVC 1.1 and 1.5 and marked unverified against the specification ([`lib.rs:17`](src/lib.rs#L17 "unverified")).
- Uncompressed and MJPEG formats only; frame-based and H.264 formats are not read.
- No camera control (exposure, focus) requests.
