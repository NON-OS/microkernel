# The Marketplace runs a terminal program in the Terminal

- **Run:** `make dev-image PROFILE=standard` of the 0.9.3 tree (standard-dev, throwaway keys) with the mirror relay, QEMU (TCG), 4 CPUs, 8 GiB, `--tpm`, `--lane usb-tablet`, a fresh disk. `tools/nonos-drive` runs setup, opens the Marketplace from the dock, searches for `micro`, installs it and opens it. 27 October 2026.
- **Change shown:** Open used to start a Linux run with no terminal. The run now reads the box of its program, and a program made for a terminal (TTY, no WAYLAND) asks the desktop shell to run `linux <package>` in the Terminal.
- **Result:** `[LINUX-INSTALL] started, in its release box linux.micro`, `[LINUX] installed`, then `[LINUX-RUN] started micro`: the Terminal comes forward and runs `linux micro`, whose policy binds `FILES_HOME TTY`, and the Marketplace says "starting it; a terminal app runs in the Terminal: linux micro".
- **Open:** micro itself stops with `open /dev/tty: no such device or address`, because a `linux` run has no controlling terminal until pseudo-terminals land.
