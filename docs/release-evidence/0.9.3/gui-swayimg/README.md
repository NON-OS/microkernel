# swayimg, the first Linux window program drawn on NØNOS

- **Run:** `make dev-image PROFILE=standard` of the 0.9.3 tree (standard-dev, throwaway keys, never a release). `tools/nonos-mirror-relay` served the pinned swayimg package. QEMU (TCG), 4 CPUs, 8 GiB, `--tpm`, a fresh disk, 1920x1080, driven by `tools/nonos-drive`: setup by keys, Ctrl+Alt+T, `market install linux.swayimg`, `linux swayimg /usr/share/icons/hicolor/64x64/apps/swayimg.png`, `=` twice, Right, a click, `q`. 27 October 2026.
- **Result:**
  - `[LINUX] policy bound: from=market ... mask=0x9 WAYLAND FILES_HOME`, then `[WAYLAND] window 800x600 at 624,283, focused true`. The window holds the image, its info text in DejaVu and `100%`.
  - Two `=` presses zoom to `121%`; `q` gives `[LINUX] process 2 exited, status 0` and the window goes.
  - No `[WAYLAND] unserved` and no `[CAP-DENY]` line; the one refusal, `inotify_init1`, is harmless. All 25 packages of the closure installed with `[LINUX] provenance Verified: index signature and checksums match`.
  - The window is see-through: the default window colour of swayimg 2.2 is `#00000000`, and the compositor blends ARGB as sent.
- **Four faults fixed on the way, each booted again:** no font in the guest (DejaVu is now stored at `/usr/share/fonts/dejavu`); `wl_output` offered at version 2 where swayimg binds 3 (version 4 is offered now); a shared mapping of a `/dev/shm` object (now a memfd when mapped shared); `msg_controllen` left as the client set it by `recvmsg` (now set on every call, with `msg_flags`, as Linux does).
- **Not shown:** resize by the window manager, a pointer drag, a scale other than 1, and a frame around the window.
