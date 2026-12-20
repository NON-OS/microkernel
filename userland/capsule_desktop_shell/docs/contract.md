# capsule_desktop_shell: the microkernel and interface contracts

This page covers the system calls the shell makes and the IPC interface it serves to applications.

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
