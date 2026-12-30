# On a machine with little memory

NØNOS runs on a machine with less memory than a desktop of its kind usually asks for, by starting
fewer things at once. This page says what changes, where the line is, and what you see.

## The least it starts on

The loader adds up what the system needs before it starts the kernel: 774 MiB
([`nonos-bootloader/src/loader/room/need.rs:28`](../../nonos-bootloader/src/loader/room/need.rs#L28 "SYSTEM_MIB")) and a kernel heap of an eighth of the memory, at
least 32 MiB and at most 256 MiB ([`nonos-bootloader/src/loader/room/need.rs:32-46`](../../nonos-bootloader/src/loader/room/need.rs#L32-L46 "HEAP_MIN_MIB")). It holds
that against what is free once the loader itself is loaded
([`nonos-bootloader/src/loader/room/need.rs:55-64`](../../nonos-bootloader/src/loader/room/need.rs#L55-L64 "least_mib")). With less, it does not start: the screen says
`This machine has too little memory` ([`nonos-bootloader/src/display/boot/refusal/platform.rs:30`](../../nonos-bootloader/src/display/boot/refusal/platform.rs#L30 "machine")),
with `Too little memory: <ram> MiB here, <least> MiB needed`
([`nonos-bootloader/src/entry/room.rs:33`](../../nonos-bootloader/src/entry/room.rs#L33 "reason")).

## Below 2 GiB free: apps start when you first open them

An app started at boot only to be ready sits idle until you open it, yet holds its program, stack
and heap from the start. On a machine with about a GiB, the apps started together left the
wallpaper, the login and Settings no room ([`src/userspace/init/spawn_plan/open_rule.rs:16-23`](../../src/userspace/init/spawn_plan/open_rule.rs#L16-L23 "Which")).
So:

- **The line.** When the system starts each app, it reads the memory free at that moment. Below
  2 GiB free ([`src/userspace/init/spawn_plan/open_rule.rs:25-26`](../../src/userspace/init/spawn_plan/open_rule.rs#L25-L26 "ROOM_BYTES")), an app of the list below is not
  started; it waits to be opened ([`src/userspace/init/spawn_plan/boot.rs:45-49`](../../src/userspace/init/spawn_plan/boot.rs#L45-L49 "started")). Free memory is
  read again for each app, so on a machine near the line the first apps start and the later ones
  wait ([`src/userspace/init/spawn_plan/held.rs:38-39`](../../src/userspace/init/spawn_plan/held.rs#L38-L39 "free_bytes")).
- **The apps that wait.** About, Calculator, Clock, the Browser, the Terminal, Files, the Audio
  Player, the Video Player, the Text Editor, Settings and Processes
  ([`src/userspace/init/spawn_plan/open_rule.rs:32-44`](../../src/userspace/init/spawn_plan/open_rule.rs#L32-L44 "ON_OPEN")).
- **The apps that never wait.** Every other app starts at boot whatever the memory, the login,
  the wallet and the City among them. The list leaves out an app reached only by its own boot
  process, and one that holds keys ([`src/userspace/init/spawn_plan/open_rule.rs:28-31`](../../src/userspace/init/spawn_plan/open_rule.rs#L28-L31 "service")).
- **An app you turned off at setup** is not started at all, low memory or not
  ([`src/userspace/init/spawn_plan/boot.rs:38-43`](../../src/userspace/init/spawn_plan/boot.rs#L38-L43 "spawned")).

## What you see

- **Nothing different at first.** Each app that waits leaves one line in the serial log, such as
  `[APP-TERMINAL] starts when first opened, 1530 MiB free`
  ([`src/userspace/init/spawn_plan/held.rs:51-52`](../../src/userspace/init/spawn_plan/held.rs#L51-L52 "as_bytes")); the screen says nothing about it.
- **The first open takes longer.** When you open such an app, the desktop finds no process for
  it and asks for a window ([`userland/capsule_desktop_shell/src/server/handlers/launcher_request/outcome.rs:56-63`](../../userland/capsule_desktop_shell/src/server/handlers/launcher_request/outcome.rs#L56-L63 "first_open"));
  the system then starts the app under its own name and hands it the window
  ([`src/userspace/init/spawn_plan/held.rs:59-65`](../../src/userspace/init/spawn_plan/held.rs#L59-L65 "start_held")). The notice says `opening a new window`
  ([`userland/capsule_desktop_shell/src/server/handlers/launcher_launch.rs:53`](../../userland/capsule_desktop_shell/src/server/handlers/launcher_launch.rs#L53 "opening")). From then on it
  runs as any other app.
- **The Terminal at login** waits the same way: the desktop opens it when you are in
  ([`userland/capsule_desktop_shell/src/server/terminal_reach.rs:16-31`](../../userland/capsule_desktop_shell/src/server/terminal_reach.rs#L16-L31 "at_login")), so it comes up a moment
  after the desktop.
- **When there is not enough memory even then**, the app stays waiting and the next open asks
  again ([`src/userspace/init/spawn_plan/held_list.rs:16-20`](../../src/userspace/init/spawn_plan/held_list.rs#L16-L20 "until")). The desktop gives each open 30 s
  ([`userland/capsule_desktop_shell/src/state/taskbar/expect.rs:36`](../../userland/capsule_desktop_shell/src/state/taskbar/expect.rs#L36 "EXPECT_MS")), then says `<App> did not
  open: no window in 30 s` ([`userland/capsule_desktop_shell/src/state/says/launch.rs:31`](../../userland/capsule_desktop_shell/src/state/says/launch.rs#L31 "NO_WINDOW")).

## The rule is tested

`userland/kernel_proofs/src/open_rule_tests.rs` holds the line and the list to the rule, and
`userland/kernel_proofs/src/held_list_tests.rs` that a start refused for want of memory leaves
the app waiting.
