# capsule_input_probe

`input_probe` is a probe of the input stack: a capsule that subscribes to key events at the input
router, takes a keyboard grab, and echoes each printable key it receives onto a full-screen
compositor surface. It exists so a minimal boot can show one keystroke travelling from a driver to
a focused capsule
([`userland/capsule_input_probe/Capsule.mk:1-8`](Capsule.mk#L1-L8 "input-echo surface"),
[`Cargo.toml:1515-1519`](../../Cargo.toml#L1515-L1519 "prove a keystroke")).
The input path is described in [Compositor](../../docs/using/desktop.md).

```text
driver.ps2_input -> input_router -> input_probe -> compositor -> driver.virtio_gpu
```

## What it does

1. `_start` sets up the heap and exits with status 1 if that fails; a failed setup exits with
   status 2 ([`userland/capsule_input_probe/src/main.rs:17-26`](src/main.rs#L17-L26 "mk_exit")).
2. Setup looks up `compositor` and `input_router` by name, sends the compositor a health check,
   and asks it for the display width, height and stride
   ([`userland/capsule_input_probe/src/setup/run.rs:30-36`](src/setup/run.rs#L30-L36 "query_display_info")).
   A stride that cannot hold a full ARGB8888 row is refused
   ([`userland/capsule_input_probe/src/clients/display_info.rs:48-52`](src/clients/display_info.rs#L48-L52 "stride")).
3. It maps `stride * height` bytes of fresh memory, registers them as an ARGB8888 surface, and
   shares the surface with the pid of the compositor
   ([`userland/capsule_input_probe/src/setup/surface.rs:28-55`](src/setup/surface.rs#L28-L55 "mk_surface_share")).
4. It paints the theme background, submits the surface to the scene at (0, 0), full size, band
   `z = 1`, and commits the whole rect as damage; on either failure it releases the surface
   ([`userland/capsule_input_probe/src/setup/run.rs:37-50`](src/setup/run.rs#L37-L50 "mk_surface_release")).
5. The loop subscribes to key events (kind mask `0b11`) and asks for a keyboard grab; the result
   of both is ignored
   ([`userland/capsule_input_probe/src/server/runner.rs:12-14`](src/server/runner.rs#L12-L14 "grab_keyboard"),
   [`userland/capsule_input_probe/src/clients/input_router.rs:7`](src/clients/input_router.rs#L7 "KIND_MASK_KEYS")).
6. It then blocks on its service inbox. A message counts only when it is a full `NINP` delivery of
   version 1, and only a key-down with a code from `0x20` to `0x7E` is drawn
   ([`userland/capsule_input_probe/src/server/runner.rs:16-35`](src/server/runner.rs#L16-L35 "INPUT_KIND_KEY_DOWN"),
   [`userland/capsule_input_probe/src/protocol.rs:27-38`](src/protocol.rs#L27-L38 "DELIVERY_MAGIC")).
7. Each drawn key goes into a 64-byte ring that restarts at 0 when full; the whole surface is
   repainted in the theme chosen in Settings and committed as damage
   ([`userland/capsule_input_probe/src/render/paint.rs:25-37`](src/render/paint.rs#L25-L37 "follow_theme"),
   [`userland/capsule_input_probe/src/state.rs:9`](src/state.rs#L9 "buf")).
8. Glyphs are 8 by 8 bitmaps scaled by 4, so 32 pixels square with a 4-pixel gap, starting at
   (8, 8); letters are drawn upper case, and a character with no glyph gets a fallback box
   ([`userland/capsule_input_probe/src/render/draw.rs:25-35`](src/render/draw.rs#L25-L35 "SCALE"),
   [`userland/capsule_input_probe/src/render/font.rs:5-12`](src/render/font.rs#L5-L12 "FALLBACK")).

## IPC and system calls

| Peer or call | Use | Source |
|---|---|---|
| `compositor`, magic `0x4E43_4D50` | `OP_HEALTHCHECK` 0x0001, `OP_SCENE_SUBMIT` 0x0002, `OP_DAMAGE_COMMIT` 0x0003, `OP_DISPLAY_INFO` 0x0008 | [`userland/capsule_input_probe/src/clients/compositor.rs:8-13`](src/clients/compositor.rs#L8-L13 "OP_SCENE_SUBMIT"), [`userland/capsule_input_probe/src/clients/display_info.rs:9`](src/clients/display_info.rs#L9 "OP_DISPLAY_INFO") |
| `input_router`, magic `NIRS` | `OP_SUBSCRIBE` 0x0002, `OP_GRAB_REQUEST` 0x0003 | [`userland/capsule_input_probe/src/protocol.rs:3-8`](src/protocol.rs#L3-L8 "OP_GRAB_REQUEST") |
| `service_lookup_into` | `MkServiceLookup` | [`userland/libc/src/slice/service.rs:45-51`](../libc/src/slice/service.rs#L45-L51 "N_MK_SERVICE_LOOKUP") |
| `ipc_call`, `ipc_recv_from` | `MkIpcCall`, `MkIpcRecvFrom` | [`userland/libc/src/ipc/slice.rs:44-51`](../libc/src/ipc/slice.rs#L44-L51 "N_MK_IPC_CALL"), [`userland/libc/src/ipc/slice_recv.rs:38-57`](../libc/src/ipc/slice_recv.rs#L38-L57 "N_MK_IPC_RECV_FROM") |
| `mmap_fresh`, `surface_register` | `MkMmap`, `MkSurfaceRegister` | [`userland/libc/src/slice/service.rs:57-60`](../libc/src/slice/service.rs#L57-L60 "N_MK_MMAP"), [`userland/libc/src/slice/surface.rs:39-42`](../libc/src/slice/surface.rs#L39-L42 "N_MK_SURFACE_REGISTER") |
| `mk_surface_share`, `mk_surface_release`, `mk_exit` | share, release, exit | [`userland/libc/src/surface_registry/share.rs:27`](../libc/src/surface_registry/share.rs#L27 "mk_surface_share"), [`userland/libc/src/surface_registry/release.rs:20`](../libc/src/surface_registry/release.rs#L20 "mk_surface_release"), [`userland/libc/src/unistd/exit.rs:20`](../libc/src/unistd/exit.rs#L20 "mk_exit") |

The router admits a grab only from the five names in `GRABBERS`, `app.input_probe` among them
([`userland/capsule_input_router/src/route/grab_rule.rs:37-38`](../capsule_input_router/src/route/grab_rule.rs#L37-L38 "app.input_probe")).

## Capabilities and endpoints

`CAPSULE_REQUIRED_CAPS := 0x1018`, IPC, Memory and GraphicsSurfaceCreate, the leaf-renderer set of
`desktop_shell`; no GraphicsDisplayQuery, since it learns the screen size from the compositor
([`userland/capsule_input_probe/Capsule.mk:6-10`](Capsule.mk#L6-L10 "0x1018"),
[`userland/capsule_input_probe/Capsule.mk:19`](Capsule.mk#L19 "CAPSULE_REQUIRED_CAPS")).
The kernel mirror requests the same three bits
([`src/userspace/capsule_input_probe/spawn.rs:53-55`](../../src/userspace/capsule_input_probe/spawn.rs#L53-L55 "GraphicsSurfaceCreate")).
No device, interrupt, filesystem, network, crypto, admin or debug bit is held. Service
`service:4792:app.input_probe`, reply `reply:4793:endpoint.app.input_probe.reply`
([`userland/capsule_input_probe/Capsule.mk:17-18`](Capsule.mk#L17-L18 "CAPSULE_SERVICE_ENDPOINT")).
State is the 64-byte ring in memory; nothing is kept across exit or reboot.

## Build and image

| Item | Value | Source |
|---|---|---|
| Kernel feature | `nonos-capsule-input-probe`, mirror `src/userspace/capsule_input_probe` | [`userland/capsule_input_probe/Capsule.mk:15-20`](Capsule.mk#L15-L20 "CAPSULE_FEATURE") |
| Fleet | `microkernel-input-probe`: PS/2 and virtio-gpu drivers, `input_router`, `compositor` and the probe, no window manager or shell | [`Cargo.toml:1515-1529`](../../Cargo.toml#L1515-L1529 "microkernel-input-probe") |
| Spawn | init spawns router, compositor, then the probe, with boot-log prefix `INPUT-PROBE` | [`src/userspace/init/spawn_plan/orchestrator.rs:102-105`](../../src/userspace/init/spawn_plan/orchestrator.rs#L102-L105 "input_probe_fleet"), [`src/userspace/init/spawn_plan/input_probe_fleet.rs:47-56`](../../src/userspace/init/spawn_plan/input_probe_fleet.rs#L47-L56 "INPUT-PROBE") |
| Make target | `nonos-mk-input-probe-inject-prod`: the fleet plus `input-probe-inject` | [`mk/20-build.mk:1668-1673`](../../mk/20-build.mk#L1668-L1673 "input-probe-inject") |
| Test only | the feature is on the test-only list no release resolve carries | [`tools/nix/config.nix:79-83`](../../tools/nix/config.nix#L79-L83 "testOnlyFeatures") |

## How a run is judged

With `input-probe-inject`, the kernel posts three Enters, `test` and three Enters, one key every 30
ticks after a 200-tick margin once the input consumer is ready
([`src/kernel_core/surface_registry/inject.rs:26-28`](../../src/kernel_core/surface_registry/inject.rs#L26-L28 "SCRIPT")).
Enter is outside the drawn range, so a good run leaves `TEST` on the surface. The probe prints
no line of its own. Not tested in this release.
