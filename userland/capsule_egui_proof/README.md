# capsule_egui_proof

`egui_proof` is a proof-of-concept app: it runs the unmodified `egui` 0.35 crate from crates.io in
a user capsule, lays out a small UI each frame, tessellates it, and paints the resulting counts
(shapes, meshes, vertices, indices, textures, atlas size) into a window. The description in its
manifest is "unmodified egui 0.35 laying out and tessellating at CPL=3"
([`userland/capsule_egui_proof/Cargo.toml:7`](Cargo.toml#L7 "unmodified egui 0.35"),
[`userland/capsule_egui_proof/Cargo.toml:16`](Cargo.toml#L16 "egui"),
[`userland/capsule_egui_proof/Cargo.lock:118-120`](Cargo.lock#L118-L120 "0.35.0")).
It is built against std
([`userland/capsule_egui_proof/Capsule.mk:1`](Capsule.mk#L1 "CAPSULE_BUILD_STD")).

## What it holds

| Crate or file | Role | Source |
|---|---|---|
| `egui` 0.35 | layout and tessellation, unchanged | [`userland/capsule_egui_proof/Cargo.toml:16`](Cargo.toml#L16 "egui") |
| `nonos_app_skeleton` | window, input and paint loop | [`userland/capsule_egui_proof/Cargo.toml:14`](Cargo.toml#L14 "nonos_app_skeleton") |
| `nonos_toolkit` | theme colour roles | [`userland/capsule_egui_proof/Cargo.toml:15`](Cargo.toml#L15 "nonos_toolkit"), [`userland/capsule_egui_proof/src/egui_proof/paint.rs:24`](src/egui_proof/paint.rs#L24 "roles") |
| `src/egui_proof/frame.rs` | one egui pass and the counts | [`userland/capsule_egui_proof/src/egui_proof/frame.rs:33`](src/egui_proof/frame.rs#L33 "pub fn run") |
| `src/egui_proof/paint.rs` | the rows and the verdict | [`userland/capsule_egui_proof/src/egui_proof/paint.rs:23`](src/egui_proof/paint.rs#L23 "pub fn paint") |

## What it does

1. `main` hands `EguiProof::new` to `nonos_app_skeleton::run_loop`
   ([`userland/capsule_egui_proof/src/main.rs:20`](src/main.rs#L20 "run_loop")), which waits for
   its peers, builds the app and serves its window frames
   ([`userland/app_skeleton/src/runner/run_loop.rs:32-43`](../app_skeleton/src/runner/run_loop.rs#L32-L43 "run_loop")).
2. The state is an `egui::Context` and two `u32` counters, clicks and frames
   ([`userland/capsule_egui_proof/src/egui_proof/app.rs:23-27`](src/egui_proof/app.rs#L23-L27 "EguiProof")).
3. Each paint adds one frame and runs `frame::run`
   ([`userland/capsule_egui_proof/src/egui_proof/app.rs:49-52`](src/egui_proof/app.rs#L49-L52 "frame::run")).
   That builds `RawInput` with only a 460 by 300 pixel `screen_rect` and runs one `run_ui` pass:
   the heading "egui on NONOS", a separator, the label `clicks N` and the button "attested"
   ([`userland/capsule_egui_proof/src/egui_proof/frame.rs:34-46`](src/egui_proof/frame.rs#L34-L46 "run_ui"),
   [`userland/capsule_egui_proof/src/egui_proof/manifest.rs:19-20`](src/egui_proof/manifest.rs#L19-L20 "WIDTH")).
4. It counts the shapes and the textures set, keeps the widest and tallest texture as the atlas
   size, tessellates at the output pixels per point, and sums the vertices and indices of every
   mesh primitive
   ([`userland/capsule_egui_proof/src/egui_proof/frame.rs:48-66`](src/egui_proof/frame.rs#L48-L66 "tessellate")).
5. `paint` clears to the theme background, writes the title line and seven rows with the
   skeleton TrueType text renderer, then the verdict
   ([`userland/capsule_egui_proof/src/egui_proof/paint.rs:25-51`](src/egui_proof/paint.rs#L25-L51 "text_ttf_mono")).
6. Any input event adds one click and asks for a repaint
   ([`userland/capsule_egui_proof/src/egui_proof/app.rs:44-47`](src/egui_proof/app.rs#L44-L47 "Repaint")).

## How a run is judged

The window reads `EGUI PROOF PASS` when the vertex count and the index count are both above 0,
otherwise `EGUI PROOF FAIL`
([`userland/capsule_egui_proof/src/egui_proof/paint.rs:44-50`](src/egui_proof/paint.rs#L44-L50 "EGUI PROOF PASS")).
That tests only that tessellation produced a nonempty mesh. A screenshot of a booted run on
25 October 2026 shows the window after `install egui_proof` in the Terminal, with 5 shapes,
1 mesh, 152 vertices, 360 indices, a 2048 by 32 atlas and `EGUI PROOF PASS`
([`docs/release-evidence/0.9.3/ksec-windows/egui_proof_1080p.png`](../../docs/release-evidence/0.9.3/ksec-windows/egui_proof_1080p.png),
[`docs/release-evidence/0.9.3/ksec-windows/README.md:1`](../../docs/release-evidence/0.9.3/ksec-windows/README.md#L1 "25 October 2026")).
There is no host test crate of its own; `demo_screen_proofs` mounts its window manifest and
checks that the window keeps its whole content area on four display modes
([`userland/demo_screen_proofs/tests/screens/app_windows.rs:38`](../demo_screen_proofs/tests/screens/app_windows.rs#L38 "egui_proof")).

## Capabilities, endpoints and window

`CAPSULE_REQUIRED_CAPS := 0x1819`, with no comment on the value
([`userland/capsule_egui_proof/Capsule.mk:10`](Capsule.mk#L10 "CAPSULE_REQUIRED_CAPS")). Decoded
against the kernel table it is CoreExec, IPC, Memory, GraphicsDisplayQuery and
GraphicsSurfaceCreate
([`src/capabilities/types/defs.rs:20-32`](../../src/capabilities/types/defs.rs#L20-L32 "GraphicsSurfaceCreate")).
No hardware, network, filesystem or debug bit is set.

- Service `service:4918:app.egui_proof`, reply `reply:4919:endpoint.app.egui_proof.reply`,
  handle `egui_proof`
  ([`userland/capsule_egui_proof/Capsule.mk:3-9`](Capsule.mk#L3-L9 "CAPSULE_SERVICE_ENDPOINT")).
- Declared IPC peers: `app.*`, `clipboard`, `compositor`, `desktop_shell`, `input_router`,
  `net.dns`, `net.sockets`, `policy`, `power`, `tool.tokei`, `vfs_pool` and `wm`
  ([`userland/capsule_egui_proof/Capsule.mk:12`](Capsule.mk#L12 "CAPSULE_IPC_PEERS")).
- Window: title "egui proof", id `0x4547_5549`, content 460 by 300 pixels plus the frame
  `window_for` adds, at (380, 240), input mask key down and button down
  ([`userland/capsule_egui_proof/src/egui_proof/manifest.rs:22-38`](src/egui_proof/manifest.rs#L22-L38 "window_for")).

State is the two counters and the `egui::Context`, in capsule memory. It reads no file and
opens no connection.

## Build and image

| Item | Value | Source |
|---|---|---|
| Make include | the top-level build reads its `Capsule.mk` | [`mk/20-build.mk:759`](../../mk/20-build.mk#L759 "capsule_egui_proof") |
| Build target | `make nonos-mk-egui_proof`; `-sign` for certificate, manifest and trailer | [`nonos-mk/capsule.mk:254`](../../nonos-mk/capsule.mk#L254 "nonos-mk-$(1)"), [`nonos-mk/capsule.mk:363`](../../nonos-mk/capsule.mk#L363 "nonos-mk-$(1)-sign") |
| Release profile | `opt-level = "z"`, LTO, one codegen unit, abort on panic, stripped | [`userland/capsule_egui_proof/Cargo.toml:18-23`](Cargo.toml#L18-L23 "profile.release") |
| Store | `/capsules/egui_proof.*` in the demo group `NONOS_STORE_DEMO_ENTRIES` | [`mk/40-boot-disk.mk:86`](../../mk/40-boot-disk.mk#L86 "NONOS_STORE_DEMO_ENTRIES"), [`mk/40-boot-disk.mk:99-102`](../../mk/40-boot-disk.mk#L99-L102 "egui_proof") |
| Nix store list | the same path in the `demo` group | [`tools/nix/store.json:52`](../../tools/nix/store.json#L52 "egui_proof") |

`Capsule.mk` sets no `CAPSULE_FEATURE` and no `CAPSULE_KERNEL_MIRROR`, so no kernel feature
embeds it; it reaches a running system from the store disk alone.

## Limits

- The meshes egui produces are counted, not rasterised: what appears on screen is text from the
  skeleton, not egui output.
- Input is not forwarded to egui: `RawInput` carries only `screen_rect`, so the button cannot be
  clicked through egui, and the counter is driven by `on_event` instead.

The app model it is built on is described in
[Applications, window manager and desktop shell](../../docs/userland/writing-an-app.md).
