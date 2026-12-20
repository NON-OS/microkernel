# Writing an app

Write a windowed app [capsule](../overview/glossary-boot-root-record.md#capsule) on `nonos_app_skeleton` and test it, step by step on `capsule_hello`, the minimal app the tree keeps as its reference.

## What you build

`capsule_hello` opens a 360 by 220 window titled `Hello NONOS` ([`userland/capsule_hello/src/hello/manifest.rs:27-38`](../../userland/capsule_hello/src/hello/manifest.rs#L27-L38 "manifest"), `manifest`), draws four labels ([`userland/capsule_hello/src/hello/paint.rs:27-45`](../../userland/capsule_hello/src/hello/paint.rs#L27-L45 "paint"), `paint`) and closes on `Esc` ([`userland/capsule_hello/src/hello/event.rs:19-24`](../../userland/capsule_hello/src/hello/event.rs#L19-L24 "on_event"), `on_event`). Every path below is the copy in hello; a new app adds the same pieces under its own name. This page covers the program and its tests, and [Shipping an app](shipping-an-app.md) covers the rest, from the declaration to the row the shell opens by name.

| Piece | Where | What it is | Page |
|---|---|---|---|
| Crate | `userland/capsule_hello/` | the `no_std` program and its `README.md` | this one |
| [Proof crate](../overview/glossary-peer-list.md#proof-crate) | `userland/apps_proofs/` | host tests on the shipping source | this one |
| Declaration | `userland/capsule_hello/Capsule.mk` | identity, [endpoints](../overview/glossary-dma-pool.md#endpoint), [capability word](../overview/glossary-boot-root-record.md#capability-word) | [Shipping an app](shipping-an-app.md) |
| Include | `mk/20-build.mk` | the line that makes the build see the capsule | [Shipping an app](shipping-an-app.md) |
| Catalogue | `tools/nix/capsules.json` | what the flake builds and the [seal](../overview/glossary-rollback-index.md#seal) signs | [Shipping an app](shipping-an-app.md) |
| Feature | `Cargo.toml` | `nonos-capsule-hello`, and the feature set that turns it on | [Shipping an app](shipping-an-app.md) |
| [Kernel mirror](../overview/glossary-hardware-broker.md#kernel-mirror) | `src/userspace/capsule_hello/` | embeds the capsule and spawns it | [Shipping an app](shipping-an-app.md) |
| Spawn | `src/userspace/init/spawn_plan/apps.rs` | starts it at boot | [Shipping an app](shipping-an-app.md) |
| Launcher row | [`userland/capsule_desktop_shell/src/state/apps/table.rs:23`](../../userland/capsule_desktop_shell/src/state/apps/table.rs#L23 "LAUNCHER_APPS") | the label a Terminal opens it by | [Shipping an app](shipping-an-app.md) |

hello has every piece but the proof crate and the launcher row. Nothing in userland names its service `app.hello`, so an image that carries hello spawns it at boot, and it then waits for a focus frame that no part of the desktop sends. [Shipping an app](shipping-an-app.md) says which images carry it and adds the row that opens it.

## Choose the right path first

Every capsule with a row in `LAUNCHER_APPS`, the table of the apps the shell opens (the dock and the Launchpad that also read it are in no image, [`userland/capsule_desktop_shell/Capsule.mk:33-40`](../../userland/capsule_desktop_shell/Capsule.mk#L33-L40 "desktop-dock")), is built on `nonos_app_skeleton` and the toolkit under it. The one row that is not a capsule is Qwen, `tool.qwen`, a window of the [Linux personality](../overview/glossary-linux-personality.md#linux-personality) ([`userland/capsule_desktop_shell/src/state/apps/table.rs:23-25`](../../userland/capsule_desktop_shell/src/state/apps/table.rs#L23-L25 "LAUNCHER_APPS"), `LauncherIcon::Qwen`). Of the 205 entries in `tools/nix/capsules.json`, 35 have a `Cargo.toml` that names `nonos_app_skeleton`, and none names `nonos_runtime` or a crate of `userland/sdk/` (counted on 2026-12-20).

- The SDK under `userland/sdk/` and the runtime `nonos_runtime` are not used by any shipped app. No `Capsule.mk` builds an SDK crate, so no SDK app is signed, enrolled or in an image; the one capsule crate that uses one, `capsule_gui_proof`, has no `Capsule.mk` either ([`userland/sdk/README.md:21-23`](../../userland/sdk/README.md#L21-L23 "capsule_gui_proof"), `capsule_gui_proof`). The examples in `userland/nonos_examples/` and `userland/sdk/examples/` are in the same position. [libc and the Rust runtimes](libc.md) describes both.
- `tools/nonos-app` is the path for an unmodified crates.io command-line program. Its `add` cross-compiles the crate, makes its [publisher](../overview/glossary-peer-list.md#publisher) keys, writes its `Capsule.mk` and include line, records it in `userland/apps.list`, and rewrites the kernel tool registry and the desktop `TOOL_APPS` table (`tools/nonos-app:276-287`, `cmd_add`). Such a tool runs in the Terminal, not in a window of its own: it is typed at the prompt, and on a `desktop-dock` build its Launchpad tile hands the Terminal its command line ([`userland/capsule_desktop_shell/src/state/tool_apps.rs:17-27`](../../userland/capsule_desktop_shell/src/state/tool_apps.rs#L17-L27 "TOOL_APPS"), `tool_command`). [Userland](README.md) lists the seven.
- An unmodified Linux program runs as a [guest](../overview/glossary-dma-pool.md#guest) of the Linux personality, not as a capsule of its own. See [The Linux personality](linux-personality.md).

Use this page for a program with its own window.

## Parts

- [Steps 1 and 2: the crate, the App trait, the window and events](writing-an-app-crate.md)
- [Step 2, continued: painting, and controls that take the pointer](writing-an-app-painting.md)
- [Steps 3 to 5: how a window opens, the proof crate, and into the image](writing-an-app-window.md)

## See also

- [Shipping an app](shipping-an-app.md)
- [Userland](README.md)
- [Manifests and capabilities](manifests-and-capabilities.md)
- [Signing and publisher keys](signing-and-publisher-keys.md)
- [IPC services](ipc-services.md)
- [Writing a driver](../drivers/writing-a-driver.md)
- [Processes and capsule spawn](../kernel/processes-and-spawn.md)
- [The desktop](../using/desktop.md)
- [Tests and proofs](../contributing/tests-and-proofs.md)
