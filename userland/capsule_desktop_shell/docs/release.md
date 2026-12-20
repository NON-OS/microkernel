# capsule_desktop_shell: the wire, state, chrome text and release

This page covers the wire format, state ownership, what the chrome says, the operating rules, the release target, evidence and checklist, and verification.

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
