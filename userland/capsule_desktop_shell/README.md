# capsule_desktop_shell

## Role

`capsule_desktop_shell` is the userland desktop chrome capsule. It owns
two full-screen surfaces: the desk at `z` 1, under every application
window (which the compositor stacks at `z` 2), with the desktop icons;
and the chrome at `z` 3 000 000, over every window, with the menu bar,
the tray, menus, toasts and dialogs, and in a build with the dock the dock
and the Launchpad. The
layering, input grabs and work area are described in
[0.9.2-notes.md](../../docs/using/desktop.md).
The dock and the Launchpad are the Cargo feature `desktop-dock`, off in every
image ([`Capsule.mk:33-40`](Capsule.mk#L33-L40 "desktop-dock")). Off, the shell draws neither,
registers no window with the wm, sets no band at the foot of the screen,
answers `OP_SPOTLIGHT_OPEN` as an op it does not serve, and runs no dock sync
or dock timers; the menu bar keeps its menus, status and clock, without the
Launchpad magnifier and menu rows; the Terminal opens once at login and the
brand brings it forward ([`src/server/terminal_reach.rs:25`](src/server/terminal_reach.rs#L25 "at_login")). On, the shell registers the dock popup
window and tells the wm the band of the dock (`OP_BOTTOM_BAND_SET`), which new
windows are placed and sized clear of.
It consumes the compositor, wm and input router services and coordinates
with the wallpaper and market capsules. No graphics hardware is touched directly. The page is
[Applications, window manager and desktop shell](../../docs/userland/writing-an-app.md).

```text
desktop_shell (this capsule)
    |
    | desk surface (z = 1) and chrome surface (z = 3 000 000), full-screen
    v
compositor --> driver.virtio_gpu0 --> display
    ^
    |
wm / wallpaper / market (peer IPC)
```

## Microkernel contract

- `MkIpcRecv` on port `4410` reads tray/spotlight/notify requests
  from app capsules.
- `MkIpcCall` against the compositor, wm, input router, wallpaper,
  market and vfs.
- `MkMmap` allocates the overlay backing buffer, sized from the
  compositor `OP_DISPLAY_INFO`.
- `MkSurfaceRegister` / `MkSurfaceShare` publish the overlay.
- `MkSpawnInstance` opens another window of an app from a menu or a Terminal. An app
  with no window open is first offered to the process started for it at
  boot, which waits idle for an open: it takes the first window, so one
  process holds one window (`state/taskbar/first_open.rs`). The menu bar
  names the focused app on every focus the window manager reports (kind 3,
  `state/taskbar/focus_moved.rs`).
- `MkPidAlive` finds tray items whose clients ended.

## Interface contract

| Op | Value | Purpose |
|---|---|---|
| `OP_HEALTHCHECK` | 0x0001 | liveness ping |
| `OP_TRAY_REGISTER` | 0x0002 | app registers a tray entry |
| `OP_TRAY_UPDATE` | 0x0003 | change the label of a tray entry |
| `OP_TRAY_REMOVE` | 0x0004 | drop a tray entry |
| `OP_NOTIFY` | 0x0005 | post a transient notification |
| `OP_SPOTLIGHT_OPEN` | 0x0006 | open the Launchpad and its search, or close it; served only with `desktop-dock` |
| `OP_OPEN_WITH` | 0x0007 | open a file in another app; only the editor, the image viewer and the players, and only a path starting with `/`; any other app is refused with a `[CAP-DENY]` line (`state/open_arg/opener.rs`) |
| `OP_TAKE_OPEN_ARG` | 0x0008 | the opened app takes the file it was opened with; a Terminal window takes a tool tile `run:` or `type:` command line instead (`state/open_arg/`) |
| `OP_ACCESSIBILITY` | 0x0009 | from a window of Settings only (E_PERM otherwise): one display colour filter, contrast and magnifier, passed to the compositor as NCMP 0x000F, its status answered (`server/handlers/accessibility.rs`) |
| `OP_ACCESSIBILITY_GET` | 0x000A | from a window of Settings only: the settings of one display as the compositor holds them (NCMP 0x0010), 16 bytes |
| `OP_FOCUS_CHILD` | 0x000F | the freshly loaded app of the asker gets the focus frame it waits on, so its window opens (the Terminal `install`, which asks only for a program holding GraphicsSurfaceCreate); the child of anyone else is E_PERM (`state/apps/focus_rule.rs`) |
| `OP_RUN_LINUX` | 0x0010 | from app.linux.run only (E_PERM otherwise, by the pid the kernel stamps): the store Open of a package whose program is for a terminal (TTY, no WAYLAND) runs `linux <package>` in the Terminal; the body is the package name, refused unless it is one, and the shell writes the line (`server/handlers/run_linux.rs`, `state/open_arg/linux.rs`) |
| `OP_LOCK_PROMPT` | 0x0011 | from a window of Settings only (E_PERM otherwise), empty body: open the passphrase prompt of the shell in the trusted band (change the passphrase, the current one first, or choose one where none is set); answered before the prompt opens, and Settings never sees the passphrase (`server/handlers/lock_prompt.rs`) |
| `OP_LOCK_STANDING` | 0x0012 | from a window of Settings only, empty body: u32 1 when a lock screen passphrase is set, 0 when not |
| `OP_LINUX_WINDOW` | 0x0013 | from app.linux.run only (E_PERM otherwise, by the pid the kernel stamps): the package a window run started for, sent before its guest starts; the body is the package name, at most 64 bytes. A Qwen tier (`qwen-<tier>`) awaits the window of the run as those of the Qwen tile, however Qwen was opened, so its icon raises a minimised one; any other package ends the wait, so its window is no tile (`server/handlers/linux_window.rs`, `state/taskbar/linux_run.rs`) |
| `OP_LAUNCH_LIST` | 0x0014 | from a Terminal process with a window on this desktop only (E_PERM otherwise, by the pid the kernel stamps and the windows the wm reported): the apps, tools and installed apps that can be opened by name, each with whether it is open, and a generation that moves only when they change; a request holding the generation now is answered "unchanged" (`server/handlers/launch_by_name/`, wire in `userland/launch_proto`) |
| `OP_LAUNCH` | 0x0015 | from the same Terminal only: open one label exactly as listed, through the menus' paths (an open app raised, else opened; the command of a tool handed to a Terminal; the consent of an installed app asked on screen), answered with opened, raised, awaiting consent or refused and the words of the shell, the same line a refusal shows on screen |
| `OP_ASK_TRUST_KEY` | 0x0016 | from a window of the Marketplace (`app.store`) only (E_PERM otherwise, by the pid the kernel stamps): ask the person to trust the developer key that signed an app built on this machine. The body is the 32-byte Ed25519 key, one byte giving the length of the app name, the name (1 to 64 bytes of printable ASCII), then the listing id (a `community.` id, at most 64 bytes, no space); anything else is E_INVAL, and a request while any prompt, the hidden screen or the lock is up is E_BUSY. Answered 0 before the prompt opens (`server/handlers/trust_key/`, `state/trust_ask.rs`) |
| `OP_ASK_UNTRUST_KEY` | 0x0019 | as `OP_ASK_TRUST_KEY`, to raise the prompt that stops trusting the key; Stop trusting sends OP_UNTRUST_LOCAL (17) |
| `OP_ASK_REVIEW` | 0x0018 | from a window of the Marketplace only (E_PERM otherwise): ask the person to post a review. The body is `u32 len | listing | u8 stars | text`: a listing id the review format takes, 1 to 5 stars, and words the review format takes on one line; anything else is E_INVAL, and a request while any prompt, the hidden screen or the lock is up is E_BUSY. Answered 0 before the prompt opens (`server/handlers/review_ask/`, `state/review_ask.rs`) |

## Lock screen

Super+L, the lid closing (when Settings says so) and the idle count lock the
screen, and only with a passphrase set (`server/lock/`, `state/lock/`,
`render/lock/`). Locked, the chrome is in the trusted band, opaque over the
whole canvas and alone: no window, menu, toast or prompt shows, and each
output has the time, the date and the field (its place from the compositor
OUTPUT_RECTS). The router is told (SESSION_LOCK) with the fields' rectangles:
it sends the shell every event and draws the pointer only over a field, and
it is told again each second while locked. A key edits the field and Enter
sends it to the keyring (OP_LOCK_CHECK); the volume, brightness and lid keys
still work, nothing else does. Wrong entries are counted by the keyring and,
after three, held back with a count down on screen. The passphrase is
chosen and changed in a prompt of the shell in the same band, which
Settings opens (OP_LOCK_PROMPT); where none is set the shell asks once a boot.
The sealed record of the keyring is kept at `/nonos/lock/record` on a boot that
keeps what is written; the shell is its only writer and hands it back to a
keyring that restarted. A boot with a passphrase set starts locked, so the
passphrase is the login; a shell that restarts while the router holds the
lock covers the screen again at once.

## Kept release roots

The kernel seals the list of release roots the person enrolled; the shell
keeps the sealed bytes at `/nonos/lock/release-roots.sealed`, beside the
lock record, in the tree of the store only the shell reaches. It holds no
key and reads none of the bytes; the only length it knows is the bound of
the wire (`nonos_lock::roots_wire::ROOTS_MAX`).

At start (`server/roots/hand.rs`) the shell hands the keyring the file as
read, or no file (`OP_ROOTS_LOAD`), once a boot. A file is taken as soon as
vfs has the early records in. "No file" is believed only once the whole
store settled, and only from a store that loaded whole or a machine where
no disk service answered (`state/roots/found.rs`). An empty file, one past
the bound, one that does not read whole, or a store that did not load whole
is held back: the keyring then gives up and enrolment of release apps stays
shut for that boot, and the shell writes nothing.

After the hand-over (`server/roots/keep.rs`) the shell asks the keyring
for a sealed list newer than the one it wrote (`OP_ROOTS_STATE`). Before
its first write the shell checks that the store has loaded a disk whole and
still shows exactly what was handed over (`state/roots/seen.rs`): a disk
that binds after a hand-over of no file can hold a list nobody handed
over, and that list is never written over. A newer list is then written
whole under the one name and persisted (`state/roots/keep.rs`). A sealed
list has one length, so the store replaces the record in one sector write
and a crash leaves the old list or the new one. A write or persist that
fails leaves the record on the disk as it was, is said once in the debug
record and in a toast, and is tried again each round. A boot that keeps
nothing writes nothing and says so. Until a newer list is on the disk, the
next boot restores the list that is there: a root enrolled since ends at
the restart, and a root removed since comes back. The toast says which,
"A removed root returns at restart until saved" when the list offered
lacks a root of the list on the disk (`state/roots/removed.rs`). A boot
whose hand-over was not taken, and a write that met a record not handed
over, after which nothing more is written or told, say that release root
changes this boot undo at restart. A hand-over the kernel answered with
`E_IO`, a seal key it could not derive, says release apps cannot be
enrolled this boot (`state/roots/toast.rs`).

A round runs every two seconds on the thread that serves the frame loop.
What a round asks on its own waits 300 ms at most, and a service that
gives no answer is asked less often, up to every eight seconds
(`state/roots/pace.rs`).

## Trust prompt

`OP_ASK_TRUST_KEY` raises the prompt "Trust this developer key?" in the
trusted band: the app name, "Apps signed by this key run on this machine
with the rights they ask for.", and "Developer key" with its id, BLAKE3-256
of the key in 64 lowercase hex digits in groups of four, spelt by
`nonos_market_proto::key_id` exactly as the Marketplace card shows it. The
buttons are Trust and Not now. Another program raised it, so it takes the
answers of `state/ctx/consent_guard.rs`: no input for its first 600 ms,
then only a click on Trust approves it; Enter or any other key never does,
and Esc or a press outside declines. While the panel cuts the id, Trust is
held. On Trust the shell sends the key alone to `market.index` as
OP_TRUST_LOCAL (11), which the market takes only from the pid that owns
`desktop_shell`, and says "Trusted the developer key of <app>" on status 0,
else "The market did not take the key (<status>)"; a decline says "Not
trusted" (`state/trust_words.rs`). Host proofs:
`userland/shell_trusted_proofs` (`trust_ask_tests.rs`,
`trust_prompt_tests.rs`, `untrust_ask_tests.rs`). `OP_ASK_UNTRUST_KEY` raises
"Stop trusting this developer key?" the same way, with Stop trusting and Keep.

`OP_ASK_REVIEW` raises "Post this review?" the same way, with the same
answers: the app, the stars, the words in quotes and what posting means.
Only a click on Post sends `OP_WRITE_REVIEW` (14) to the market, which signs
with the review key of the machine; the toast says "Posted the review of
<app>" or "Review not posted:" and why, in words (`state/review_words.rs`,
`review_ask_tests.rs`).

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

1. `_start` initializes the heap, with room for a back frame each for the desk and the chrome at 4K (`src/heap_size.rs`).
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

## Wire format

20-byte header followed by a typed payload, magic `0x4E44_5348`
("NDSH"), version 1.

## State ownership

`Context` owns: peer ports, display dims, the desk and chrome backings,
the grabs it holds, the tray table, the window tracking of the apps, toasts,
next request id.

## What the chrome says

- The menu bar draws the labels of the tray (`OP_TRAY_REGISTER`) between the menu
  titles and the status cluster; labels that do not fit are counted in a
  "+N" (`render/topbar/tray.rs`, `state/tray/fit.rs`). A label is status
  text, not a control.
- The battery glyph and percent are drawn only for a reading the kernel
  gives. `MkBatteryStatus` refuses on every machine today (the kernel has no
  AML interpreter to read ACPI `_BST`), so no battery is shown rather than
  "AC". There is no unread-notification dot: a notification is its toast.
- A launch that opens nothing says so, from a menu, a Terminal, a dialog,
  Ctrl+Alt+Esc, or with `desktop-dock` the dock: "<App> turned off at setup", the reason of Qwen,
  or "<App> did not open" (`apps_off/open.rs`). With `desktop-dock`, a tool tile hands the
  Terminal its command line (`state/open_arg/`). `pastel` runs at once,
  since it prints its help with no arguments. Every other tool is typed
  with the cursor after it, ready for its arguments. Open With answers the
  file manager with an error when the app could not be started, and drops
  the path it held for it.
- A refused package says why in words ("Package: signature or digest failed
  verification"), and a desktop New, Rename, Move or Delete the file service
  refused gives its reason ("Could not delete: the folder is not empty"),
  `state/says/`. Deleting a folder removes it with everything in it, as
  the prompt says.

## Operating rules

- No `unsafe` past `_start` and `mk_mmap`.
- No `panic!`, `unwrap`, `expect`, `todo!`, `unimplemented!`.
- One function per file where non-trivial; `mod.rs` re-exports only.

## Release target

x86_64-nonos-user.

## Release evidence

`cargo check --features microkernel-core,nonos-production,nonos-capsule-desktop-shell`
must compile clean.

## Release checklist

- [x] 15-line license header on every file
- [x] `Capsule.mk` mask `0x1100105D`, Debug optional
- [x] Spawn grants no bit the mask lacks
- [x] Kernel mirror at `src/userspace/capsule_desktop_shell/`
- [x] Cert + manifest baked
- [x] Spawn wired
- [ ] QEMU spawn-verify (blocked by OVMF #PF)

## Explicit non-goals today

- The Launchpad search (`desktop-dock` only) covers apps, tools and installed programs, not
  files or the content of other capsules.
- No tray icons beyond text label (deferred until toolkit images).
- No notification persistence across restart.
- Two global chords, reserved by the input router: Ctrl+Alt+Esc brings
  Process Manager forward, and Ctrl+Alt+Delete, the secure attention chord,
  opens the prompt of the system (Hide screen, or go back) and shows a hidden
  screen again (`state/attention.rs`, `server/handlers/attention.rs`).
  Hiding is not a lock: there are no accounts yet, so anyone at the
  keyboard can show the screen with the chord.
- The trusted path (`server/trusted_band.rs`): while a permission prompt,
  the system prompt or the hidden screen is up, the chrome is placed in
  the compositor trusted band (z 0x4000_0000) and taken from its own; no
  window can cover it, no screenshot holds it, and the router gives the
  shell every key and click. Input frames are believed from the input
  router the registry names, by its pid; only the router of the image can
  hold that name (the publisher gate, L52), so a restarted router is
  believed at once (`state/input_source_rule.rs`, `server/input_source.rs`).

## Verification

- `nonos-ci/run-static-checks.sh` clean (desktop shell policy
  ownership markers live in userland; render path routes through
  compositor IPC; kernel source free of desktop-shell state markers).
- `make nonos-mk-host-trust-verify` verifies
  the baked `desktop_shell.manifest.bin`.
- Kernel cargo check matrix passes with `nonos-capsule-desktop-shell`.
- Host proofs: `userland/desktop_proofs` (`tray_share_tests.rs` holds the
  per-client share and the removal of ended clients' items on the real
  tray table).
