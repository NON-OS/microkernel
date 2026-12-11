# Linux windows in the NØNOS frame

- **Run:** a development image of the Standard profile with the Wayland bridge and the heap fix, QEMU (TCG), 4 CPUs, 8 GiB.
- **Result:** the window of a Wayland guest (swayimg) is drawn inside the frame of the toolkit (`nonos_toolkit::decorations`): the NØNOS title bar with the title of the app, minimise, maximise and close, the border and an opaque background, as the Terminal beside it has. Clicking close ends swayimg with status 0. Clicking maximise keeps the title bar and fills the screen below the menu bar, opaque; a few pixels of the frame margin still show the desktop at its edges.
- **Not shown:** dragging by the title bar and minimise.
- **Screenshots:** `swayimg-window.png`, `swayimg-maximised.png`.
