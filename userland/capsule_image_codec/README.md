# capsule_image_codec

`capsule_image_codec` is a userland decode service. A client puts the bytes of
an image file in a surface it shares, sends the handle and the length
([`decode.rs:31-33`](src/server/handlers/decode.rs#L31-L33 "byte_len")), and gets back a
new shared ARGB8888 surface handle with the width, height, stride and length
([`decode.rs:53-67`](src/server/handlers/decode.rs#L53-L67 "register_argb_surface")). It
decodes with the toolkit PNG, BMP, GIF, JPEG and raw LZ4 decoders, reads the image
dimensions first, and refuses an image over 16,777,216 pixels before it allocates
([`decode_sized.rs:27`](src/server/handlers/decode_sized.rs#L27 "MAX_OUT_PIXELS"),
[`decode_sized.rs:51-64`](src/server/handlers/decode_sized.rs#L51-L64 "decode_sized")).
The image viewer is its client
([`decode.rs`](../capsule_image_viewer/src/viewer/decode.rs)). The page is
[Audio and media](../../docs/using/audio.md).

Service endpoint: `service:4412:image_codec`.
Reply endpoint: `reply:4413:endpoint.image_codec.reply`
([Capsule.mk](Capsule.mk#L8-L9 "CAPSULE_SERVICE_ENDPOINT")).

Ops ([`ops.rs:17-22`](src/protocol/ops.rs#L17-L22 "OP_HEALTHCHECK"),
dispatched in [`runner.rs:54-60`](src/server/runner.rs#L54-L60 "OP_HEALTHCHECK")):
- `OP_HEALTHCHECK`
- `OP_DECODE_PNG`
- `OP_DECODE_BMP`
- `OP_DECODE_LZ4_RAW`
- `OP_DECODE_JPEG`
- `OP_DECODE_GIF`

## Outputs

Each decode answers with a surface the client attaches and copies from. A client
has to attach it before its next decode request, within 30 s, and while it
runs ([`outputs.rs:34`](src/server/outputs.rs#L34 "HOLD_MS"),
[`outputs.rs:56-66`](src/server/outputs.rs#L56-L66 "sweep"),
[`runner.rs:56`](src/server/runner.rs#L56 "sweep")). image_codec then lets the surface
go: it unmaps it, and the kernel frees the slot of the surface once no client maps it.
A client that attached in time keeps its view until it releases. At most four
outputs are held at once, the oldest let go first
([`outputs.rs:33`](src/server/outputs.rs#L33 "MAX_HELD"),
[`outputs.rs:75`](src/server/outputs.rs#L75 "hold"); proven by
[`outputs_tests.rs`](../image_codec_proofs/src/outputs_tests.rs)).
Until this release nothing was let go, so every decoded image kept its memory,
plus one of the 256 surface slots of the machine, for as long as the machine ran.

## Authority

Required caps `0x3018` (IPC | Memory | GraphicsSurfaceCreate |
GraphicsSurfaceMap) ([Capsule.mk](Capsule.mk#L13 "CAPSULE_REQUIRED_CAPS"),
[`caps.toml:9-19`](../../abi/caps.toml#L9-L19 "IPC")). No driver caps.

## Errors

20-byte header with magic `0x474D_494E` ("NIMG" in little-endian byte
order), version 1 ([`header.rs:17-19`](src/protocol/header.rs#L17-L19 "MAGIC")). A
malformed request gets a typed errno back
([`decode.rs:19`](src/protocol/decode.rs#L19 "parse"),
[`runner.rs:51`](src/server/runner.rs#L51 "respond")): `E_BAD_MAGIC` (wrong magic),
`E_BAD_VERSION` (version mismatch), `E_BAD_LEN` (too short, or not the declared
length), `E_BAD_OP` (unknown op), `E_INVAL` (bad body), `E_UNSUPPORTED` (codec or
format not supported), `E_NOMEM` (an image over the pixel limit, or the surface
allocation failed) ([`errno.rs:17-23`](src/protocol/errno.rs#L17-L23 "E_INVAL")).

## Kernel integration

Embedded and spawned through the signed `spawn_verified`
([`spawn.rs:58`](../../src/userspace/capsule_image_codec/spawn.rs#L58 "spawn_verified")),
gated by `nonos-capsule-image-codec` in
[`desktop_services.rs:53-54`](../../src/userspace/init/spawn_plan/desktop_services.rs#L53-L54 "nonos"),
and in the `microkernel-desktop-offline` feature set that the desktop builds on
([`Cargo.toml:1194`](../../Cargo.toml#L1194 "nonos")). Build with
`make nonos-mk-image-codec` ([`capsule.mk:254`](../../nonos-mk/capsule.mk#L254 "nonos")).
