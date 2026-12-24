# capsule_linux_box

The Linux box: one Linux program run in the box its caller names, and
nothing else. It is capsule_linux's own tree (`../capsule_linux/src/linux`),
built with the `box-only` feature (`linux/box_only.rs`) and signed as a
capsule of its own, with the fewest rights a boxed run needs. A development
capsule: only a development seal enrolls it.

## Role

A caller holding ProcessSpawn starts it through MkToolRun as
`tool.linux.box`, with `linux --box <box> <program> [arguments]` as its
words (`src/userspace/capsule_linux_box`). The agent runner runs its sealed
tests here. The box is armed before the program is named, and the run ends
with the BOX REPORT and its `[BOX]` line, as a boxed run of `linux` does in
the Terminal.

A run whose words do not open with `--box` is refused before anything is
armed or started. The capsule installs and removes nothing, starts no store
run, and carries neither the built-in BusyBox nor the window frame.

## Authority

```text
CAPSULE_REQUIRED_CAPS = 0x100000079
  CoreExec, IPC, Memory
  Crypto       getrandom for the guest
  FileSystem   the store's programs, and the run's private folders
  ForeignExec  the guest process, made and answered by this capsule
CAPSULE_OPTIONAL_CAPS = 0x100    Debug, the guest console
CAPSULE_IPC_PEERS     = vfs_pool
```

No Network, so a box's guests reach nothing off the machine. No StoreWrite,
LocalSign or StreamImport: it installs and vouches for nothing. No GfxQuery
or GfxCreate: a box shows no window. Its one peer is the store, so the
person's files (`user_files`), the network services, the clipboard and the
window manager refuse every send of it. A strict box holds its run to a
memory ceiling (`docs/using/linux-box.md`).

It answers on `app.linux.box` (5016) and `endpoint.app.linux.box.reply`
(5017).

## Verification

`userland/capsule_linux_proofs/src/tests/box_only_tests.rs` holds the box
rule with the feature off and on, and `cargo test --features box-only`
compiles the shared files as the box builds them. Not run on hardware or in
a booted image yet.

## Explicit non-goals today

No shell of its own: a run names the program, from the store. No window, no
network, no install. One run per start.
