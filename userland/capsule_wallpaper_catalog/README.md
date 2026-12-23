# capsule_wallpaper_catalog

`wallpaper_catalog` is a catalogue service: a CPL=3 capsule that serves the built-in wallpaper
images over IPC. It answers how many wallpapers exist, their slugs and sizes, and streams each
image back in chunks of at most 4096 bytes. It decodes nothing; the `wallpaper` capsule is its
client, which decodes and paints
([`userland/capsule_wallpaper_catalog/Cargo.toml:3-4`](Cargo.toml#L3-L4 "capsule_wallpaper"),
[`userland/capsule_wallpaper/src/catalog_client/proto.rs:17`](../capsule_wallpaper/src/catalog_client/proto.rs#L17 "wallpaper_catalog")).
The page is [System apps and services](../../docs/using/apps.md).

```text
wallpaper (client)
        |  OP_GET_COUNT / OP_GET_SLUG / OP_GET_SIZE / OP_GET_CHUNK
        v
wallpaper_catalog -- pins from nonos_wallpapers, bytes read through vfs
```

## The catalogue

The pins (slug, offset, length, SHA-256) are built in from `nonos_wallpapers`, written by
`tools/nonos-wallpaper-pack`; this release pins 19 wallpapers
([`userland/nonos_wallpapers/src/pins.rs:17-23`](../nonos_wallpapers/src/pins.rs#L17-L23 "PINS")).
The bytes live in the store entry `/Wallpapers/collection`, every wallpaper end to end in catalogue
order, or, on an installed disk that kept only some, one file each at `/Wallpapers/<slug>.jpg`
([`userland/nonos_wallpapers/src/lib.rs:35-42`](../nonos_wallpapers/src/lib.rs#L35-L42 "COLLECTION")).
The vfs streams entries under `/Wallpapers/` from the device and never loads them whole
([`userland/nonos_disk_map/src/container.rs:57`](../nonos_disk_map/src/container.rs#L57 "STREAMED_PREFIX")).

## What it does

1. Sets up the heap (exit 1 on failure) and registers the name `wallpaper_catalog` on port
   4110 (exit 2 on failure)
   ([`userland/capsule_wallpaper_catalog/src/main.rs:32-40`](src/main.rs#L32-L40 "bootstrap::register"),
   [`userland/capsule_wallpaper_catalog/src/bootstrap/port.rs:17`](src/bootstrap/port.rs#L17 "4110")).
2. Polls its port with `ipc_recv_from` and a 0 ms timeout into a 4128-byte buffer, yielding when
   nothing is there
   ([`userland/capsule_wallpaper_catalog/src/server/runner.rs:23-34`](src/server/runner.rs#L23-L34 "mk_yield"),
   [`userland/capsule_wallpaper_catalog/src/protocol/limits.rs:17-18`](src/protocol/limits.rs#L17-L18 "IPC_PAYLOAD_MAX")).
3. `serve` answers every frame exactly once with `ipc_reply`
   ([`userland/capsule_wallpaper_catalog/src/server/serve.rs:29-44`](src/server/serve.rs#L29-L44 "Every path answers once")).
4. For a chunk it holds one wallpaper at a time: asked for another, it drops the held one first,
   reads the window of the collection at the pin offset (or the file alone when there is no
   collection), and checks the length and the SHA-256 against the pin
   ([`userland/capsule_wallpaper_catalog/src/catalog/held.rs:51-93`](src/catalog/held.rs#L51-L93 "sha256")).
5. Once the last chunk of a wallpaper has gone out it lets the bytes go
   ([`userland/capsule_wallpaper_catalog/src/server/handlers/op_get_chunk.rs:22-40`](src/server/handlers/op_get_chunk.rs#L22-L40 "release(index)")).

Size and slug are answered from the pins without reading the store
([`userland/capsule_wallpaper_catalog/src/catalog/get_size.rs:19-22`](src/catalog/get_size.rs#L19-L22 "pinned length")).

## Wire format

Every request and reply starts with a 16-byte little-endian header: `op` u16, `status` u16,
`index` u32, `offset` u32, `payload_len` u32
([`userland/capsule_wallpaper_catalog/src/protocol/hdr.rs:17-35`](src/protocol/hdr.rs#L17-L35 "HDR_LEN")).

| Operation | Request | Reply payload | Source |
|---|---|---|---|
| `OP_GET_COUNT` 0x0001 | nothing | count, u32 | [`userland/capsule_wallpaper_catalog/src/server/handlers/op_get_count.rs:22-25`](src/server/handlers/op_get_count.rs#L22-L25 "OP_GET_COUNT") |
| `OP_GET_SIZE` 0x0002 | index | byte length, u32 | [`userland/capsule_wallpaper_catalog/src/server/handlers/op_get_size.rs:22-27`](src/server/handlers/op_get_size.rs#L22-L27 "OP_GET_SIZE") |
| `OP_GET_CHUNK` 0x0003 | index, offset | up to 4096 bytes from the offset | [`userland/capsule_wallpaper_catalog/src/server/handlers/op_get_chunk.rs:29-30`](src/server/handlers/op_get_chunk.rs#L29-L30 "CHUNK_MAX") |
| `OP_GET_SLUG` 0x0004 | index | slug bytes | [`userland/capsule_wallpaper_catalog/src/server/handlers/op_get_slug.rs:22-27`](src/server/handlers/op_get_slug.rs#L22-L27 "OP_GET_SLUG") |

| Status | Value | When | Source |
|---|---|---|---|
| `E_OK` | 0 | answered | [`userland/capsule_wallpaper_catalog/src/protocol/errno.rs:17`](src/protocol/errno.rs#L17 "E_OK") |
| `E_BAD_LEN` | 90 | frame shorter than the header, sent under op and index 0 | [`userland/capsule_wallpaper_catalog/src/server/serve.rs:33-36`](src/server/serve.rs#L33-L36 "E_BAD_LEN") |
| `E_INVAL` | 22 | unknown op | [`userland/capsule_wallpaper_catalog/src/server/serve.rs:42`](src/server/serve.rs#L42 "E_INVAL") |
| `E_NOT_FOUND` | 91 | no wallpaper at that index | [`userland/capsule_wallpaper_catalog/src/protocol/errno.rs:20`](src/protocol/errno.rs#L20 "E_NOT_FOUND") |
| `E_RANGE` | 93 | chunk offset past the end; rejected, not clamped | [`userland/capsule_wallpaper_catalog/src/server/handlers/op_get_chunk.rs:25-28`](src/server/handlers/op_get_chunk.rs#L25-L28 "E_RANGE") |
| `E_IO` | 5 | the store could not be read, or its bytes are not the pinned ones | [`userland/capsule_wallpaper_catalog/src/protocol/errno.rs:22-23`](src/protocol/errno.rs#L22-L23 "E_IO") |

A refusal reason is formatted once per wallpaper as `[WALLPAPER-CATALOG] <slug>: <why>` and
written only when the process holds Debug
([`userland/capsule_wallpaper_catalog/src/catalog/say.rs:27-40`](src/catalog/say.rs#L27-L40 "debug_line_if_held")).
Its manifest grants no Debug bit
([`tools/nix/capsules.json:2018-2019`](../../tools/nix/capsules.json#L2018-L2019 "optional_caps")),
so a built image prints none.

## Capabilities and endpoints

`CAPSULE_REQUIRED_CAPS := 0x59`, CoreExec, IPC, Memory and FileSystem. FileSystem is for reading
the wallpapers asked for through vfs; CoreExec is for `MkGetPid`, the pid each vfs read names
([`userland/capsule_wallpaper_catalog/Capsule.mk:13-16`](Capsule.mk#L13-L16 "MkGetPid")).
The kernel mirror requests the same `0x59`
([`src/userspace/capsule_wallpaper_catalog/spawn.rs:36`](../../src/userspace/capsule_wallpaper_catalog/spawn.rs#L36 "0x59")).
It writes nothing, holds no hardware, network or display bit, and keeps no per-caller state
beyond the one image it is streaming. Service `service:4110:wallpaper_catalog`, reply
`reply:4111:endpoint.wallpaper_catalog.reply`
([`userland/capsule_wallpaper_catalog/Capsule.mk:11-12`](Capsule.mk#L11-L12 "CAPSULE_SERVICE_ENDPOINT")).

## Build and image

| Item | Value | Source |
|---|---|---|
| Kernel feature | `nonos-capsule-wallpaper-catalog`, mirror `src/userspace/capsule_wallpaper_catalog` | [`userland/capsule_wallpaper_catalog/Capsule.mk:9-17`](Capsule.mk#L9-L17 "CAPSULE_FEATURE") |
| Feature set | part of `microkernel-desktop-offline` | [`Cargo.toml:1171`](../../Cargo.toml#L1171 "microkernel-desktop-offline"), [`Cargo.toml:1200`](../../Cargo.toml#L1200 "nonos-capsule-wallpaper-catalog") |
| Spawn | desktop fleet, boot-log prefix `WALLPAPER-CATALOG`; init restarts it when it ends | [`src/userspace/init/spawn_plan/desktop_fleet/spawn_wallpaper_catalog.rs:20-29`](../../src/userspace/init/spawn_plan/desktop_fleet/spawn_wallpaper_catalog.rs#L20-L29 "WALLPAPER-CATALOG"), [`src/userspace/init/supervisor/watch_rule.rs:57`](../../src/userspace/init/supervisor/watch_rule.rs#L57 "wallpaper_catalog") |
| Make | `make nonos-mk-wallpaper_catalog`, `-sign` for its signed files | [`mk/20-build.mk:772`](../../mk/20-build.mk#L772 "capsule_wallpaper_catalog"), [`nonos-mk/capsule.mk:254`](../../nonos-mk/capsule.mk#L254 "nonos-mk-$(1)") |
| Store | `/Wallpapers/collection` packed from `nonos-data/wallpapers` | [`mk/40-boot-disk.mk:172-174`](../../mk/40-boot-disk.mk#L172-L174 "NONOS_STORE_WALLPAPER_ENTRIES") |

## Host proofs

`userland/wallpaper_catalog_proofs` mounts the protocol, catalogue and server files
([`userland/wallpaper_catalog_proofs/src/lib.rs:24-27`](../wallpaper_catalog_proofs/src/lib.rs#L24-L27 "capsule_wallpaper_catalog"),
[`userland/wallpaper_catalog_proofs/src/server.rs:21-27`](../wallpaper_catalog_proofs/src/server.rs#L21-L27 "serve.rs")),
sends `serve` random and boundary frames and checks each is answered once with chunks inside
their wallpaper
([`userland/wallpaper_catalog_proofs/src/serve_tests.rs:95`](../wallpaper_catalog_proofs/src/serve_tests.rs#L95 "any_frame_is_answered_once_and_chunks_stay_inside_their_wallpaper")),
and checks that a changed byte is refused
([`userland/wallpaper_catalog_proofs/src/pin_tests.rs:62`](../wallpaper_catalog_proofs/src/pin_tests.rs#L62 "a_changed_byte_on_the_device_is_refused_not_shown")).
