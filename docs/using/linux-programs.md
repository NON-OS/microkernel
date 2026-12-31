# Linux programs

Run Linux programs such as a shell, Python and SQLite from the NONOS Terminal, and know what they can reach and what they cannot.

## Parts

- [What is installed](linux-programs-installed.md)
- [Files and network](linux-programs-files-and-network.md)

## Run a program

Type `linux`, the program and its arguments in the Terminal:

```
linux sh
linux python3
linux python3 /usr/share/nonos/tour/mandelbrot.py
linux sqlite3
linux lua -e "print(_VERSION)"
linux john --test=0
```

Not tested in this release.

All but `linux sqlite3` come from the tour the image carries at `/usr/share/nonos/tour/README` in the Linux tree, which lists a few more, such as `linux zstd -b1`.

- A bare name is looked for along the guest PATH; a name with a slash is a path in the Linux tree. `linux` alone prints `usage: linux [--box strict|offline|learn|allow:<folder|net:host:port>,...] <program> [arguments]`. To run a program in a sealed box and get a report of what it tried, see [Run a program in a box](linux-box.md).
- The output of the program appears in the Terminal and the keyboard is its input. `Ctrl+C` sends it SIGINT, which a program may catch or ignore, as on Linux. Pressed three times within 2 seconds, it ends the program with SIGKILL, which no program can catch; after the second press the Terminal says `linux: press Ctrl+C once more within 2 seconds to end the program`. A program ended this way exits with status 137.
- One Linux program runs at a time. A second one is refused with `linux: a Linux program is already running in a terminal; one runs at a time, so end it (Ctrl-C) first`.
- A name that is an installed Marketplace package, such as `linux monero` or `linux gcc` for the GCC app image, runs the program that package was installed as, with the options its listing gives and those you type ([`userland/capsule_linux/src/linux/terminal_launch/launch.rs:43`](../../userland/capsule_linux/src/linux/terminal_launch/launch.rs#L43 "image_word")). An app image's word is checked before the PATH; see [Programming languages](languages.md).
- A name nothing holds is answered with `command not found`, and the line says where it looked.

The program runs under the [Linux personality](../overview/glossary-linux-personality.md#linux-personality), the [capsule](../overview/glossary-boot-root-record.md#capsule) `capsule_linux`, which answers every Linux system call the program makes. The kernel itself knows nothing of Linux.

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
sequenceDiagram
    participant T as Terminal
    participant K as kernel
    participant L as capsule_linux
    T->>K: linux python3
    K->>L: start in the terminal role
    L->>L: prove the program, make private directories
    L-->>T: output on the screen
    T->>L: keyboard input
    L-->>T: exit, private directories removed
```

The Terminal asks the kernel to start `capsule_linux` in the terminal role. Before any page of a program from the store runs, the personality checks that it carries a proof that verifies. The store programs below are signed under the Linux userland publisher and enrolled like any capsule. The built-in BusyBox is part of the image of the personality itself, measured when the personality was admitted.

## Programs with a window

A program whose box grants `WAYLAND` opens its own window on the NØNOS desktop. The personality carries a Wayland bridge: the program speaks the Wayland protocol to it, and the bridge hands the drawing to the compositor and the window manager, so the window has a title bar, moves, resizes and closes like any other. The box decides what else the program reaches. KeePassXC, for example, has a window and a home folder and no network.

Seven programs in the catalogue are listed with a window: swayimg, Telegram Desktop, KeePassXC, foot, mpv, zathura and the DarkFi chat app, and so are the app images of LibreOffice and Telegram Desktop. For Telegram the evidence shows its welcome screen and no more. [What is new in 0.9.3](../release/0.9.3-what-is-new.md) lists the boots that show each one.

## What does not work

- A Linux system call the personality does not serve returns ENOSYS. Which calls are served and which are refused is on [the Linux personality page](../userland/linux-personality.md).
- A program is told the machine has one CPU, whatever it has. That is only what the Linux personality reports to its guests: the kernel itself schedules on every core, and the threads of a program can run on several cores at once.
- No internet unless a box names where it may go, as above.
- Nothing a program writes outlives it, except what a `>` redirect keeps.
- More packages come from the Linux tab of the Marketplace, or `market list` in the Terminal; see [Marketplace](marketplace.md).

## When `linux` does not start

- The app list of setup has a `Linux and Qwen` switch. When it is off, the kernel refuses `tool.linux`, `tool.qwen` and `tool.model-fetch` with EACCES, and the Terminal prints `linux: the kernel refused to start it`. Safe Mode turns every optional app off for the boot, and Recovery keeps only Files and the text editor beside the Terminal and Settings.
- `linux: not installed in this build` means the image has no Linux personality.

## Hardware report

`sh`, `python3`, `sqlite3` and `john`: Works on an x86_64 laptop (Intel Gemini Lake, 8 GB), hardware report of 6 October 2026; the image commit was not recorded.

The host tests of the personality passed on 2026-12-21: `capsule_linux_proofs` (1308 tests) and `terminal_line_proofs` (421).

## Where this comes from

The source behind the facts above, at the commit in the footer.

- Run a program
  - The commands of the tour, `zstd` among them: `userland/linux_userland/tour/README:5-16`.
  - PATH lookup and the usage line: `requested` in [`userland/capsule_linux/src/linux/terminal.rs:51-64`](../../userland/capsule_linux/src/linux/terminal.rs#L51-L64 "requested").
  - Ctrl+C three times: `Presses` in `userland/capsule_linux/src/linux/console/intr_press.rs`, sent by `settle_tty_interrupt` in `userland/capsule_linux/src/linux/serve/family_tty.rs`.
  - Store programs signed under the Linux userland publisher: `LINUX_USERLAND_CAPSULE` in [`userland/linux_userland/Userland.mk:107-110`](../../userland/linux_userland/Userland.mk#L107-L110 "LINUX_USERLAND_CAPSULE").
- What is installed
  - The store Linux programs: `linux` in `tools/nix/store.json:100`.
  - Sources pinned by `sha256`: [`tools/nix/sources.txt:1-5`](../../tools/nix/sources.txt#L1-L5 "sha256"); `mruby` by commit at [`tools/nix/sources.txt:32`](../../tools/nix/sources.txt#L32 "mruby").
  - Static, non-PIE x86-64 musl: `LDFLAGS` in `tools/nonos-linux-userland-build:67-72`.
  - The other names of `python3` and `tclsh`: `userland/linux_userland/nonos-links:1-3`.
  - BusyBox built in: `BUILT_IN` in [`userland/capsule_linux/src/linux/built_in.rs:27-30`](../../userland/capsule_linux/src/linux/built_in.rs#L27-L30 "BUILT_IN"). The 305 names are read from the shipped binary, `userland/capsule_linux/guests/busybox.elf`.
  - No incremental-mode charset files: `LINUX_USERLAND_STORE_DEPS` in [`userland/linux_userland/Userland.mk:198-201`](../../userland/linux_userland/Userland.mk#L198-L201 "LINUX_USERLAND_STORE_DEPS").
- Files: what a program sees, and how to share them
  - The tree is read-only: `writable` in `userland/capsule_linux/src/linux/file/root.rs:59-65`.
  - The private directories: `PRIVATE` in [`userland/capsule_linux/src/linux/file/private/names.rs:28`](../../userland/capsule_linux/src/linux/file/private/names.rs#L28 "PRIVATE").
  - 16 MiB and 1536 names: `PRIVATE` and `PRIVATE_NAMES` in [`userland/capsule_linux/src/linux/file/system/declared/sizes.rs:75`](../../userland/capsule_linux/src/linux/file/system/declared/sizes.rs#L75 "PRIVATE_NAMES").
  - Input under 1 MiB: `read_input` in [`userland/capsule_terminal/src/jobs/tool_redirect_input.rs:28-38`](../../userland/capsule_terminal/src/jobs/tool_redirect_input.rs#L28-L38 "read_input").
  - Output kept up to 1 MiB: `finish` in [`userland/capsule_terminal/src/jobs/capture_end.rs:28-50`](../../userland/capsule_terminal/src/jobs/capture_end.rs#L28-L50 "finish").
  - A pipe is refused: `admit` in [`userland/nonos_shell/src/tool_admit.rs:32-43`](../../userland/nonos_shell/src/tool_admit.rs#L32-L43 "admit").
- Network
  - The terminal role asks for no optional capability: `TERMINAL` in [`src/userspace/capsule_linux/roles.rs:79-86`](../../src/userspace/capsule_linux/roles.rs#L79-L86 "TERMINAL").
  - Loopback only: `not_loopback` in [`userland/capsule_linux/src/linux/net/policy.rs:33-41`](../../userland/capsule_linux/src/linux/net/policy.rs#L33-L41 "not_loopback").
  - No internet once a model is open: `refuse_inet` in [`userland/capsule_linux/src/linux/net/offline.rs:40-42`](../../userland/capsule_linux/src/linux/net/offline.rs#L40-L42 "refuse_inet").
- What does not work
  - One CPU reported: `CPUS` in [`userland/capsule_linux/src/linux/file/system/declared/sizes.rs:26`](../../userland/capsule_linux/src/linux/file/system/declared/sizes.rs#L26 "CPUS").
- When `linux` does not start
  - The `Linux and Qwen` switch: `tool_off` in [`src/userspace/init/app_choice/names.rs:57-58`](../../src/userspace/init/app_choice/names.rs#L57-L58 "tool_off").
  - Safe Mode and Recovery: `BootProfile` in [`src/userspace/init/app_choice/profile.rs:41-42`](../../src/userspace/init/app_choice/profile.rs#L41-L42 "BootProfile").

## See also

- [Terminal](terminal.md)
- [The Linux personality](../userland/linux-personality.md)
- [Local AI](local-ai.md)
- [Marketplace](marketplace.md)
- [Files](files.md)
