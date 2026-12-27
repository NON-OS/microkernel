# Writing an app: the window, the proofs and the image

Steps 3 to 5: how a window opens, where the host tests of an app live, and the way into the image; part of [Writing an app](writing-an-app.md).

## 3. How a window opens

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
sequenceDiagram
    participant S as desktop shell
    participant K as kernel
    participant A as app
    participant W as wm
    S->>K: mk_spawn_instance
    K-->>S: ENOENT
    S->>A: focus frame
    A->>W: open_window
    A->>A: paint
```

A click on the app tile makes the desktop shell ask the kernel for a new window with `mk_spawn_instance`. For an app the kernel keeps no extra-window entry for, it answers `ENOENT`, and the shell sends the running app a focus frame instead; [Shipping an app](shipping-an-app.md) has the details. The app then opens its window: `open_window` maps a surface and asks the `wm` to place it ([`userland/app_skeleton/src/setup/open.rs:26-43`](../../userland/app_skeleton/src/setup/open.rs#L26-L43 "open_window"), `announce`), and the app paints.

`run` sets up the heap, then waits in `idle::wait` ([`userland/app_skeleton/src/runner/entry.rs:35-46`](../../userland/app_skeleton/src/runner/entry.rs#L35-L46 "heap_init"), `heap_init`). The wait ends only on an 8-byte `NCTL` focus frame whose sender is the desktop shell pid ([`userland/app_skeleton/src/runner/idle.rs:24-42`](../../userland/app_skeleton/src/runner/idle.rs#L24-L42 "DESKTOP_SHELL"), `DESKTOP_SHELL`). The Terminal `run` command sends the same frame from the pid of the Terminal itself (`userland/capsule_terminal/src/command/builtin/nox/run.rs:44-49`, `mk_ipc_send_to_pid`), which the skeleton drops, so `run` does not open an app built on the skeleton.

On the first focus frame the app looks up the `compositor`, `wm`, `input_router` and `toolkit` services, up to `READY_ATTEMPTS`, 256 times ([`userland/app_skeleton/src/discover/require.rs:22-44`](../../userland/app_skeleton/src/discover/require.rs#L22-L44 "READY_ATTEMPTS"), `require_peers`), and keeps what it found; a lookup that fails is tried again on the next focus frame ([`userland/app_skeleton/src/runner/open_peers.rs:29-37`](../../userland/app_skeleton/src/runner/open_peers.rs#L29-L37 "open_peers"), `open_peers`). It then builds the app and runs its frame loop ([`userland/app_skeleton/src/runner/entry.rs:48-70`](../../userland/app_skeleton/src/runner/entry.rs#L48-L70 "open_peers"), `frame_loop`). Before the loop, `boot` fits the window to the display, calls `open_window`, follows the theme and paints the first frame; only then does it raise the window, subscribe to input, and run the app's own `after_first_frame`, the reads the first frame is not drawn with, painting again with what they brought ([`userland/app_skeleton/src/runner/boot_steps.rs:60-70`](../../userland/app_skeleton/src/runner/boot_steps.rs#L60-L70 "bring_up"), `bring_up`). A peer slow to answer then holds only what waits on it, never the first frame ([`userland/app_skeleton/src/app/behavior.rs:39-41`](../../userland/app_skeleton/src/app/behavior.rs#L39-L41 "after_first_frame"), `after_first_frame`).

When the window closes, an app started at boot goes back to waiting. An instance the kernel started for an extra window carries the argument `--nonos-window-instance` and exits instead, so its memory is cleared and its slot freed ([`userland/app_skeleton/src/runner/ephemeral.rs:27-28`](../../userland/app_skeleton/src/runner/ephemeral.rs#L27-L28 "INSTANCE_ARG"), `INSTANCE_ARG`). An app that fails says so in one `[APP-FAIL]` line ([`userland/app_skeleton/src/runner/ephemeral.rs:27-30`](../../userland/app_skeleton/src/runner/ephemeral.rs#L27-L30 "INSTANCE_ARG"), `say`), but the kernel takes that line only from a capsule holding Debug ([`src/syscall/contract/cap_table/mk_device.rs:45`](../../src/syscall/contract/cap_table/mk_device.rs#L45 "can_debug"), `can_debug`).

## 4. The proof crate

No check requires a proof crate for an app; `check_driver_proofs.py` covers [driver capsules](../overview/glossary-dma-pool.md#driver-capsule) only ([`scripts/check_driver_proofs.py:42-54`](../../scripts/check_driver_proofs.py#L42-L54 "unproved"), `unproved`). The apps that have tests keep their decisions in small files with no drawing or IPC in them, and host tests mount those files unchanged with `#[path]`. Apps without a crate of their own share `userland/apps_proofs`, which mounts, for example, the Calculator files (`userland/apps_proofs/src/lib.rs:31-81`, `calc`). It depends on `nonos_app_skeleton` without default features, so the types of the skeleton build on the host ([`userland/apps_proofs/Cargo.toml:21`](../../userland/apps_proofs/Cargo.toml#L21 "nonos_app_skeleton"), `nonos_app_skeleton`).

hello has no tests in this release. Its `on_event` is such a file, and a test of it in `apps_proofs` would look like this. It is not in the tree and was not compiled for this release:

```rust
// lib.rs
#[path = "../../capsule_hello/src/hello/event.rs"]
pub mod hello_event;
#[cfg(test)]
mod hello_tests;

// hello_tests.rs
use crate::hello_event::on_event;
use nonos_app_skeleton::{EventOutcome, InputEvent, InputKind, KEY_ENTER, KEY_ESC};

fn key(code: u32) -> InputEvent {
    InputEvent { kind: InputKind::KeyDown, flags: 0, code, x: 0, y: 0, delta_x: 0, delta_y: 0, timestamp_ns: 0 }
}

#[test]
fn esc_closes_and_other_keys_do_nothing() {
    assert!(on_event(key(KEY_ESC)) == EventOutcome::Close);
    assert!(on_event(key(KEY_ENTER)) == EventOutcome::Idle);
}
```

At this commit `proofs-apps_proofs` passes with 252 tests, and `proofs-desktop_proofs`, which mounts and tests the launcher table and the shell colours, with 237. A crate of your own goes directly under `userland/` with a name ending in `_proofs` and a committed `Cargo.lock`, or the flake does not run it ([`tools/nix/checks.nix:18-19`](../../tools/nix/checks.nix#L18-L19 "_proofs"), `proofDirs`). [Tests and proofs](../contributing/tests-and-proofs.md) covers the rest, from regenerating `inputs.json` to passing clippy.

## 5. Into the image

The program and its tests are half the work. [Shipping an app](shipping-an-app.md) takes the crate the rest of the way: the `Capsule.mk` and its capability word, the include line, the Cargo feature and profile, the kernel mirror, the spawn-plan entry, the `LAUNCHER_APPS` row, the publisher keys and a [development image](../overview/glossary-claim-epoch.md#development-image) to boot it in.
