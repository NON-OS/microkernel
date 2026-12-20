# capsule_desktop_shell: authority, privacy, lifecycle and failures

This page covers the authority the shell holds, its privacy posture, its runtime lifecycle, its failure model and the surface implemented today.

## Authority

`Capsule.mk` declares `CAPSULE_REQUIRED_CAPS := 0x1100105D` and `CAPSULE_OPTIONAL_CAPS := 0x100`:

| Bit | Capability | Purpose |
|---|---|---|
| 0x0001 | CoreExec | run user code |
| 0x0004 | Network | ask `net.dhcp.client` its lease for the tray indicator |
| 0x0008 | IPC | recv on 4410 + send to peers, the clipboard among them for Ctrl+V in the rename box and, with `desktop-dock`, the Launchpad search |
| 0x0010 | Memory | overlay backing + tray + notify tables |
| 0x0040 | FileSystem | list the root and ask the state of the store through vfs (`src/vfs_client`); vfs serves only a holder of FileSystem |
| 0x0100 | Debug (optional) | the frame-time counter lines and the stuck-setup line; only a `capsule-serial-debug` build grants it |
| 0x1000 | GraphicsSurfaceCreate | register the overlay surface |
| 0x1000000 | SpawnWindow | open another window of an app |
| 0x10000000 | Keyring | the lock screen: check, set and load the passphrase verifier through `keyring` (`src/keyring_client`), whose endpoint admits only a holder of it |

No display query: the compositor gives the shell its size. No driver or
crypto cap.

## Privacy posture

| Invariant | How `capsule_desktop_shell` honors it |
|---|---|
| NO LOGS | Debug is optional, so the `MkDebug` lines (a stuck setup in `wait_for_setup.rs`, the `shell-frametime` counter) reach serial only on a build with `capsule-serial-debug`. The `microkernel-desktop-base` feature set, and so `microkernel-desktop-gui`, turns that feature on today. Spawn `debug_tag` empty. |
| NO TRACES | No notification history past visible TTL. No tray persistence. No spotlight query log. |
| EPHEMERAL | Zero files. Overlay backing in private anonymous mmap that vanishes on exit. |
| NOT LINUX | NONOS Mk-tag syscall ABI; wire is the NDSH header, not D-Bus or systemd-shaped. |
| PRIVACY MICROKERNEL | Seven required bits. A compromise stays bounded to the overlay surface + peer IPC channels. |

## Runtime lifecycle

1. `_start` initializes the heap, with room for a back frame each for the desk and the chrome at 4K ([`src/heap_size.rs`](../src/heap_size.rs)).
2. `setup::prime::run()`:
   - `peers::resolve()` finds the compositor, input router, wm and
     wallpaper, and the market if it is there.
   - `overlay::allocate()` asks the compositor for the canvas size and
     mmaps the backing.
   - `register::register_overlay()` publishes surface + scene_submit at z=1.
   - Healthchecks each peer; sets wallpaper policy.
   - With `desktop-dock`, `open_chrome_windows` registers the dock with the
     wm as a popup window, so the hit test sends clicks on it to the shell,
     and sets the band of the dock at the foot of the screen.
   `wait_for_setup` retries the whole setup every 250 ms until it holds.
3. Server loop drains IPC, refreshes the clock, retries its input and wm
   subscriptions, removes ended clients' tray items, and repaints the
   overlay on damage.

## Failure model

- Peer lookup or surface registration fails at startup: setup is retried
  every 250 ms.
- Tray table full: `E_NOMEM`; app retries. One client holds at most half the
  tray (`PER_OWNER`), and past it is answered the same way.
- A tray app that ended without removing its items: removed every two
  seconds while the loop turns, and at once when a register finds the tray
  full (`server/reap_tray.rs`, `state/tray/ended.rs`).
- Notification flood: bounded queue; oldest dropped.

## Current implemented surface

| Concern | File |
|---|---|
| Entry + IPC loop | `server/runner/*.rs`, `wait_for_setup.rs` |
| Per-op handlers | `server/handlers/*.rs` |
| Tray table | `state/tray/{mod,entry,table}.rs` |
| Input grabs | `state/grab_rule.rs`, `server/grabs.rs` |
| Context | `state/context.rs`, its groups in `state/ctx/` |
| Setup peers resolution | `setup/prime/peers.rs` |
| Overlay mmap | `setup/prime/overlay.rs` |
| Surface register + scene_submit | `setup/prime/register.rs` |
| Setup driver | `setup/prime/run/*.rs` |
| Compositor client | `compositor_client/*.rs` |
| wm / wallpaper / market / vfs clients | `wm_client/`, `wallpaper_client/`, `market_client/`, `vfs_client/` |
| Render (chrome paint) | `render/*.rs` |
| Wire protocol | `protocol/*.rs` |
