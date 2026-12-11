# Telegram Desktop in the NØNOS frame

- **Run:** one TCG boot of a development image with the Wayland bridge, the `/proc` fix and `WAYLAND_DEBUG` on for every guest. Telegram Desktop 5.0.1 (Qt 6) installed through the mirror relay in the box of its listing: WAYLAND, NET_ANON and FILES_HOME.
- **Result:** about nine minutes after `linux telegram-desktop` under TCG, its window is in the frame with the welcome screen drawn whole. Before the `/proc` fix the window never came: libdispatch opens `/proc/<tid>/stat` for each worker and trapped when the open failed.
- **Network:** every connection goes through the box to the SOCKS5 port and is refused while the anonymity sessions are not up; the test machine reached only the package mirror, so neither network could fetch its directory. A sign-in needs a boot with the network open.
- **Screenshots:** `telegram-desktop.png`, `telegram-window.png`.
