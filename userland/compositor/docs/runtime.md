# compositor: authority, privacy, lifecycle and failures

This page covers what the compositor is allowed to do and what it keeps, its runtime lifecycle, its failure model, and what is implemented today.

## Authority

`Capsule.mk` declares `CAPSULE_REQUIRED_CAPS := 0x7818` and `CAPSULE_OPTIONAL_CAPS := 0x100`:

| Bit | Capability | Purpose |
|---|---|---|
| 0x0008 | IPC | recv on port 4310 + send to the display drivers |
| 0x0010 | Memory | scene, damage and attach cache; the GOP and canvas buffers |
| 0x0800 | GraphicsDisplayQuery | read the framebuffer size on the GOP path |
| 0x1000 | GraphicsSurfaceCreate | register the GOP present surface |
| 0x2000 | GraphicsSurfaceMap | map each window surface and the primary surface of the GPU |
| 0x4000 | GraphicsPresent | `MkSurfacePresent` on the GOP path |

`Debug` is optional: only a `capsule-serial-debug` build grants it, and
the code of the compositor makes no debug call. No `CoreExec`, `Driver`,
`Mmio`, `Irq`, `Dma`, `Pio`, `Network`, `Crypto`, `FileSystem`,
`Hardware`, `Admin` or `RegisterService` capability is requested.

## Privacy posture

| Invariant | How `compositor` honors it |
|---|---|
| NO LOGS | No debug output; the spawn `debug_tag` is the empty string. |
| NO TRACES | Scene, damage, focus and cursor live only in process memory. No frame is written anywhere. |
| EPHEMERAL | Zero files. The attach cache (`state/attach.rs`) holds surface mappings for the life of each handle. |
| NOT LINUX | NONOS Mk syscall ABI. The wire format is the NCMP header, not Wayland. |
| PRIVACY MICROKERNEL | Six required bits, all graphics or IPC. No Network, FileSystem or Crypto path. |
| TRUSTED PATH | the fourth mark of the band is white while the trusted band is held, so a prompt or the lock with it is the system and a lookalike drawn by a window is not. The lock screen and permission prompts are drawn in the trusted band: no client layer can be placed in it or raised into it, no screenshot holds it, and the input router gives its holder every key and click while it is up (`server/trusted_notice.rs`). |

## Runtime lifecycle

1. `_start` initialises the heap; `wait_for_setup` asks for the first
   announced display driver and, after 500 ms with none, also tries the
   firmware framebuffer, taking whichever answers.
2. `fit_canvas` gives clients a half-size canvas on panels of 2560 by
   1440 or more (`setup/canvas_scale.rs`); each damaged rectangle is
   doubled onto the screen.
3. Only then does it register the `compositor` service.
4. The loop alternates between `drain_ipc` and `tick`. `tick` paints each
   damaged rectangle: background, every layer bottom to top through the
   attach cache, then the cursor, and presents it.
5. Every 240 frames the whole screen is marked damaged so a region an
   under-reporting client left stale heals.

## Failure model

- No display path yet: `wait_for_setup` keeps retrying; the service is
  not registered until one answers.
- `mk_surface_attach` on the handle of a layer fails for 60 frames in a row:
  the layer is dropped and its rectangle repainted.
- A FLUSH waits up to 400 ms (`display/call.rs` FLUSH_MS): a whole
  1920x1080 frame costs virtio-gpu 18 ms (median, TCG), but up to 327 ms
  while capsules spawn and the driver waits for a processor. CURSOR keeps
  100 ms, setup and polls 250 ms, and the first CAPS 3 s. A lost reply costs
  a late frame; `scanout_error_reported` notes a failed
  present once and the loop continues. A refused FLUSH leaves its
  rectangle damaged for the next frame; ESTALE also has the next pass ask
  SURFACE again.
- A driver whose CAPS has no MODE_SET answering STATE with LOST and dark
  (bootfb once a GPU driver has its scanout, L79) is a display that left,
  notice or not: the desktop moves to the best other display announced,
  scene, focus and damage kept, every output damaged whole there. It never
  goes back to the boot framebuffer, last in the kernel list
  (`display/poll_rule.rs`, `display/return_rule.rs`).
- A malformed request gets a typed errno (`E_BAD_MAGIC`, `E_BAD_VERSION`,
  `E_BAD_LEN`, `E_BAD_OP`, `E_INVAL`, `E_PERM`).

## Current implemented surface

| Concern | File |
|---|---|
| Entry + IPC drain loop | `server/runner/{entry,drain,dispatch}.rs` |
| Per-op handlers | `server/handlers/{health,scene_submit,scene_remove,damage_commit,focus_set,cursor_update,input_subscribe,display_info}.rs` |
| Reply builder | `server/respond.rs` |
| Scene table, raise order, reaping | `state/scene/*.rs`, `state/scene_raise.rs`, `state/scene_submit.rs`, `state/scene_remove.rs` |
| Who may raise | `state/raise_rule.rs` |
| Damage accumulator | `state/damage/` (coalesced until no two rectangles touch); the sender bound, `state/damage_bound.rs` |
| Focus record | `state/focus.rs` |
| Cursor tracker | `state/cursor.rs` |
| Attach cache | `state/attach.rs` |
| Context (owned by runner) | `state/context.rs` |
| Frame loop (paint, cursor, present) | `frame_pacer/{tick,to_screen,composite,cursor,drain_batch,hw_cursor}.rs` |
| Software blitter and 2x upscale | `sw_blitter/*.rs` |
| Wire protocol (header/ops/errno/limits) | `protocol/*.rs` |
| Display wire client (calls, back-off, poll and hint rules) | `display/*.rs`, `frame_pacer/present_wire.rs`, `server/runner/upkeep.rs`, `server/handlers/display_hint.rs` |
| Setup (wire, GOP, canvas, upgrade, poll) | `setup/*.rs`, `wait_for_setup.rs` |
