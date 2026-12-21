# capsule_wallpaper

## Role

`capsule_wallpaper` paints the desktop background. It registers one
full-screen surface, submits it to the compositor at `z` 0, below the desktop
shell overlay and every application window, and keeps it painted with the
wallpaper the policy store names. The chosen images come from the wallpaper
catalog over IPC; a built-in picture is linked in so the background is up
before any fetch returns. The page is
[System apps and services](../../docs/using/apps.md).

```text
policy (Field::Wallpaper) --> wallpaper --> wallpaper catalog (JPEG bytes)
                                  |
                                  | decode, scale to cover, paint into the backing
                                  v
                    own surface at z 0 --> compositor (OP_SCENE_SUBMIT)
```

## Endpoint and capabilities

| Item | Value |
|---|---|
| Service endpoint | `service:4340:wallpaper` ([`userland/capsule_wallpaper/Capsule.mk:8`](Capsule.mk#L8 "CAPSULE_SERVICE_ENDPOINT")) |
| Reply endpoint | `reply:4341:endpoint.wallpaper.reply` ([`userland/capsule_wallpaper/Capsule.mk:9`](Capsule.mk#L9 "CAPSULE_REPLY_ENDPOINT")) |
| Capabilities | `0x1818`: IPC, Memory, GraphicsDisplayQuery, GraphicsSurfaceCreate ([`userland/capsule_wallpaper/Capsule.mk:12`](Capsule.mk#L12 "CAPSULE_REQUIRED_CAPS")) |
| Optional | `0x100` Debug, granted only by a `capsule-serial-debug` build, for its console lines ([`userland/capsule_wallpaper/Capsule.mk:17`](Capsule.mk#L17 "CAPSULE_OPTIONAL_CAPS"), [`src/userspace/capsule_wallpaper/spawn.rs:53-57`](../../src/userspace/capsule_wallpaper/spawn.rs#L53-L57 "serial_debug_cap")) |
| IPC peers | compositor, desktop_shell, policy, wallpaper_catalog and others ([`userland/capsule_wallpaper/Capsule.mk:20`](Capsule.mk#L20 "CAPSULE_IPC_PEERS")) |

## Lifecycle

`_start` initialises the heap (exit status 1 on failure), runs setup until it
succeeds, yielding 64 times between tries, then serves
([`userland/capsule_wallpaper/src/main.rs:40-46`](src/main.rs#L40-L46 "_start"), [`userland/capsule_wallpaper/src/wait_for_setup.rs:19-30`](src/wait_for_setup.rs#L19-L30 "wait_for_setup")). Setup looks up `compositor` up to
256 times, health-checks it, asks the display size, maps an anonymous ARGB8888
backing of stride times height bytes, registers it as a surface and shares it
with the compositor ([`userland/capsule_wallpaper/src/setup/prime/run.rs:26-64`](src/setup/prime/run.rs#L26-L64 "run"), [`userland/capsule_wallpaper/src/setup/prime/backing.rs:32-49`](src/setup/prime/backing.rs#L32-L49 "allocate")). A refused register unmaps
the backing ([`userland/capsule_wallpaper/src/setup/prime/register.rs:41-57`](src/setup/prime/register.rs#L41-L57 "give_back")).

First paint fills `0xFF0A0B0D` and decodes the built-in
`nonos-data/wallpapers/nonos-canyon-neon.jpg` on a worker thread, or inline when
no worker starts ([`userland/capsule_wallpaper/src/first_paint/job.rs:26-45`](src/first_paint/job.rs#L26-L45 "DEFAULT_ARGB"), [`userland/capsule_wallpaper/src/first_paint/embedded.rs:22-23`](src/first_paint/embedded.rs#L22-L23 "EMBEDDED"), [`userland/capsule_wallpaper/src/first_paint/step.rs:31-40`](src/first_paint/step.rs#L31-L40 "start")).
It then submits the surface at z 0 with a 250 ms budget; a timeout counts as
taken, a refusal is retried with a backoff from 8 to 256 loop turns
([`userland/capsule_wallpaper/src/server/scene/register.rs:38-76`](src/server/scene/register.rs#L38-L76 "first_submit"), [`userland/capsule_wallpaper/src/state/backoff.rs:24-26`](src/state/backoff.rs#L24-L26 "MAX_WAIT"), [`userland/capsule_wallpaper/src/state/submit_rule.rs:32-37`](src/state/submit_rule.rs#L32-L37 "taken")).

Each loop turn drains the inbox without waiting, keeps the surface registered
and committed, runs the catalog subscriber and the fade, and waits for vsync
when nothing moved ([`userland/capsule_wallpaper/src/server/runner/entry.rs:28-45`](src/server/runner/entry.rs#L28-L45 "run")).

## Catalog path

Every 300 loop turns the subscriber reads `Field::Wallpaper` from policy with a
200 ms budget ([`userland/capsule_wallpaper/src/subscriber/tick.rs:27-51`](src/subscriber/tick.rs#L27-L51 "POLL_EVERY"), [`userland/capsule_wallpaper/src/policy_client/get_wallpaper.rs:20-49`](src/policy_client/get_wallpaper.rs#L20-L49 "get_wallpaper")). A worker thread
fetches that index from `wallpaper_catalog`: size first (500 ms), then chunks of
at most 4096 bytes, 15 000 ms for the first of a try and 1000 ms for each next
one, for an image of at most 2 000 000 bytes
([`userland/capsule_wallpaper/src/catalog_client/budget.rs:30-36`](src/catalog_client/budget.rs#L30-L36 "FIRST_CHUNK_MS"), [`userland/capsule_wallpaper/src/catalog_client/download.rs:37-91`](src/catalog_client/download.rs#L37-L91 "MAX_IMAGE_BYTES"), [`userland/capsule_wallpaper/src/catalog_client/proto.rs:24`](src/catalog_client/proto.rs#L24 "CHUNK_MAX")). A download
cut short is kept and resumed on the next try for the same index
([`userland/capsule_wallpaper/src/subscriber/job/plan.rs:120-134`](src/subscriber/job/plan.rs#L120-L134 "finish")). A failed index is held until the next policy read
([`userland/capsule_wallpaper/src/subscriber/job/plan.rs:69-74`](src/subscriber/job/plan.rs#L69-L74 "want")). The bytes must be a JPEG of at most 4096 by 4096 and 1920 times 1080
pixels ([`userland/capsule_wallpaper/src/paint/decode_jpeg.rs:23-51`](src/paint/decode_jpeg.rs#L23-L51 "MAX_PIXELS")); the picture is scaled to cover the surface
([`userland/capsule_wallpaper/src/paint/blit_argb.rs:21-44`](src/paint/blit_argb.rs#L21-L44 "scale_cover")) and committed.

## Wire

Requests use a 20-byte header, magic `NWLP`, version 1, op, flags, request id
and payload length, which must equal the rest of the message; the payload is at
most 256 bytes ([`userland/capsule_wallpaper/src/protocol/header.rs:17-19`](src/protocol/header.rs#L17-L19 "MAGIC"), [`userland/capsule_wallpaper/src/protocol/decode.rs:21-43`](src/protocol/decode.rs#L21-L43 "parse"), [`userland/capsule_wallpaper/src/protocol/limits.rs:17`](src/protocol/limits.rs#L17 "IPC_PAYLOAD_MAX")). Replies
carry a 4-byte status; errors are negative POSIX numbers
([`userland/capsule_wallpaper/src/protocol/errno.rs:17-22`](src/protocol/errno.rs#L17-L22 "E_ACCES")).

| Op | Gate | Body | Effect |
|---|---|---|---|
| 1 HEALTHCHECK | none | empty | status 0 |
| 2 SET_WALLPAPER | `desktop_shell` or `policy`, else `E_ACCES` | 4-byte ARGB in 8 bytes, or a decode request: kind (1 PNG, 2 BMP, 3 raw LZ4, 4 JPEG), width, height, length, data | solid fill, or a nearest-neighbour stretch of the decoded picture ([`userland/capsule_wallpaper/src/server/handlers/set_wallpaper.rs:27-65`](src/server/handlers/set_wallpaper.rs#L27-L65 "SETTERS"), [`userland/capsule_wallpaper/src/decode_client/header.rs:36-63`](src/decode_client/header.rs#L36-L63 "parse_decode_req")) |
| 3 GET_WALLPAPER | none | empty | 24 bytes: colour, policy, width, height, alpha ([`userland/capsule_wallpaper/src/server/handlers/get_wallpaper.rs:21-30`](src/server/handlers/get_wallpaper.rs#L21-L30 "handle")) |
| 4 SET_POLICY | none | 8 bytes, policy 0 to 4 | stores Fill, Fit, Stretch, Center or Tile ([`userland/capsule_wallpaper/src/state/policy.rs:19-37`](src/state/policy.rs#L19-L37 "Policy")) |
| 5 FADE | none | target alpha up to 255, duration in ms | a linear fade sampled at vsync ([`userland/capsule_wallpaper/src/server/handlers/fade.rs:26-56`](src/server/handlers/fade.rs#L26-L56 "handle"), [`userland/capsule_wallpaper/src/state/fade.rs:53-67`](src/state/fade.rs#L53-L67 "sample")) |

An unknown op is `E_BAD_OP` with an empty body and `E_INVAL` with one
([`userland/capsule_wallpaper/src/server/runner/dispatch.rs:33-38`](src/server/runner/dispatch.rs#L33-L38 "E_BAD_OP")). The stored policy is reported by GET_WALLPAPER;
no paint path reads it.

## Explicit non-goals today

The capsule paints one full-screen background and nothing else: no second
surface, no input, no window management, and no writing of the chosen wallpaper
(that belongs to the policy store). It reads no files and keeps no history of
past wallpapers. It decodes JPEG, PNG, BMP and raw LZ4 only, into buffers of
fixed maximum size.

## Images and tests

`nonos-capsule-wallpaper` is in `microkernel-desktop-offline` and every desktop
built on it ([`Cargo.toml:1199`](../../Cargo.toml#L1199 "nonos-capsule-wallpaper")). `wallpaper_catalog_proofs` includes the catalog client,
JPEG decode, blit, fill, first paint, backoff, submit rule and subscriber job of
this capsule by `#[path]` ([`userland/wallpaper_catalog_proofs/src/lib.rs:42-71`](../wallpaper_catalog_proofs/src/lib.rs#L42-L71 "path")); `service_header_proofs`
includes its protocol ([`userland/service_header_proofs/src/lib.rs:38`](../service_header_proofs/src/lib.rs#L38 "capsule_wallpaper")).

## Parts

- [The microkernel and interface contracts, authority, privacy and persistence](docs/contracts.md)
- [The runtime lifecycle, the failure model and the implemented surface](docs/lifecycle.md)
- [The wire format, state, operating rules, release and verification](docs/release.md)
