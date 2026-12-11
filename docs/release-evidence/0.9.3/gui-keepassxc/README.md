# KeePassXC in the NØNOS frame

- **Run:** one TCG boot of a development image with the Wayland bridge, FUTEX_WAKE_OP served and the window wait, with `WAYLAND_DEBUG` on for every guest. KeePassXC 2.7.8 (Qt 5.15) installed through the mirror relay in the box of its listing: WAYLAND and FILES_HOME, no network.
- **Result:** about two minutes after `linux keepassxc` its window is in the frame with the welcome screen drawn whole. Before FUTEX_WAKE_OP was served the window never came: Qt 5 `QSemaphore::release` wakes only through that operation.
- **Not shown:** a database made, an entry copied and pasted, the clipboard cleared.
- **Screenshots:** `keepassxc-desktop.png`, `keepassxc-window.png`.
