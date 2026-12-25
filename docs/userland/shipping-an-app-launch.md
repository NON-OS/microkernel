# Shipping an app: steps 5 to 9, from the spawn plan to a checked image

The last five steps: start the app at boot, give it a launcher tile, sign and enroll it, then build an image, see it run and check it; part of [Shipping an app](shipping-an-app.md).

## 5. The spawn-plan entry

`spawn_hello` starts hello at boot when its feature is on, and does nothing without it ([`src/userspace/init/spawn_plan/apps.rs:79-85`](../../src/userspace/init/spawn_plan/apps.rs#L79-L85 "spawn_hello"), `spawn_hello`). It is one call in the `spawn` of the spawn plan ([`src/userspace/init/spawn_plan/apps.rs:21-32`](../../src/userspace/init/spawn_plan/apps.rs#L21-L32 "spawn"), `spawn`).

- `capsule` skips an app turned off at first-boot setup ([`src/userspace/init/spawn_plan/boot.rs:28-39`](../../src/userspace/init/spawn_plan/boot.rs#L28-L39 "capsule"), `capsule_off`). Only the names `capsule_off` lists can be turned off, so a new app always starts unless it is given a switch ([`src/userspace/init/app_choice/names.rs:24-36`](../../src/userspace/init/app_choice/names.rs#L24-L36 "capsule_off"), `capsule_off`).
- The serial log then shows `[APP-HELLO] capsule spawned`, or the reason the gate refused it ([`src/userspace/init/capsule_boot/run.rs:23-35`](../../src/userspace/init/capsule_boot/run.rs#L23-L35 "boot_log"), `boot_log`).
- Safe Mode refuses the names in `NOT_SAFE`, which include `app.hello` ([`src/kernel_core/process_spawn/capsule_spawn/runner/profile_refuse.rs:24`](../../src/kernel_core/process_spawn/capsule_spawn/runner/profile_refuse.rs#L24 "NOT_SAFE"), `NOT_SAFE`). A new app runs under every [boot profile](../overview/glossary-amnesic-boot.md#boot-profile) unless it is added there. [Boot modes](../install/boot-modes.md) describes the five.
- Init restarts the system services in `WATCHED` when they end, and no app is among them ([`src/userspace/init/supervisor/watch_rule.rs:28-39`](../../src/userspace/init/supervisor/watch_rule.rs#L28-L39 "WATCHED"), `WATCHED`). An app started at boot does not exit when its window closes; if it ends anyway, an app with no extra-window slots stays gone until the next boot.

## 6. The launcher row

The shell opens the apps of `LAUNCHER_APPS`, a fixed array of 17 rows (`userland/capsule_desktop_shell/src/state/apps/table.rs`, `LAUNCHER_APPS`), each by its label typed in a Terminal ([`userland/capsule_desktop_shell/src/server/handlers/launch_by_name/launch.rs:52`](../../userland/capsule_desktop_shell/src/server/handlers/launch_by_name/launch.rs#L52 "LAUNCHER_APPS")). The dock and the Launchpad that also list it are built only with `desktop-dock`, which no image turns on ([`userland/capsule_desktop_shell/Capsule.mk:33-40`](../../userland/capsule_desktop_shell/Capsule.mk#L33-L40 "desktop-dock")). A row is an icon, a label, the service name and whether the app has a dock tile (`userland/capsule_desktop_shell/src/state/apps/kinds.rs`, `LauncherApp`). To add one:

- Grow the array length by one and add the row with your service name, `app.hello` for hello.
- Choose a `LauncherIcon`. A new one needs a variant and an arm in `icon_bytes` that maps it to a toolkit `IconId` ([`userland/capsule_desktop_shell/src/render/icons.rs:32-51`](../../userland/capsule_desktop_shell/src/render/icons.rs#L32-L51 "IconId"), `icon_bytes`); a new glyph also needs an `IconId` ([`userland/toolkit/src/icons/id.rs:18`](../../userland/toolkit/src/icons/id.rs#L18 "IconId"), `IconId`) and its mask, in the same place in the toolkit `MASKS` table ([`userland/toolkit/src/icons/table.rs:20-23`](../../userland/toolkit/src/icons/table.rs#L20-L23 "MASKS"), `MASKS`).
- Put a dock row before the image viewer row. The dock tiles lead the table ([`userland/capsule_desktop_shell/src/state/apps/table.rs:50-56`](../../userland/capsule_desktop_shell/src/state/apps/table.rs#L50-L56 "DOCK_APPS"), `DOCK_APPS`), and the host test `the_image_viewer_is_launchable_but_off_the_dock` fails unless every row but the image viewer is on the dock ([`userland/desktop_proofs/src/tests/instance_tests/pids.rs:47-55`](../../userland/desktop_proofs/src/tests/instance_tests/pids.rs#L47-L55 "the_image_viewer_is_launchable_but_off_the_dock"), `the_image_viewer_is_launchable_but_off_the_dock`). A Launchpad-only row means changing that test.
- Keep the label short. A notice holds `TOAST_TEXT_MAX`, 48 bytes ([`userland/capsule_desktop_shell/src/state/toast/item.rs:23`](../../userland/capsule_desktop_shell/src/state/toast/item.rs#L23 "TOAST_TEXT_MAX"), `TOAST_TEXT_MAX`), and `a_launch_that_opened_nothing_says_why` checks that every label survives whole beside each reason a launch can fail ([`userland/desktop_proofs/src/tests/says_tests/launches.rs:39-58`](../../userland/desktop_proofs/src/tests/says_tests/launches.rs#L39-L58 "a_launch_that_opened_nothing_says_why"), `a_launch_that_opened_nothing_says_why`). The longest reason takes 34 bytes ([`userland/capsule_desktop_shell/src/state/says/launch.rs:45-57`](../../userland/capsule_desktop_shell/src/state/says/launch.rs#L45-L57 "not_opened"), `not_opened`), so a label longer than 14 bytes fails the test.

A label typed in a Terminal ends in `request_service` when the app has no window to raise ([`userland/capsule_desktop_shell/src/apps_off/open.rs:70`](../../userland/capsule_desktop_shell/src/apps_off/open.rs#L70 "request_service")), and that asks the kernel for a new window with `mk_spawn_instance` ([`userland/capsule_desktop_shell/src/server/handlers/launcher_request/outcome.rs:54-66`](../../userland/capsule_desktop_shell/src/server/handlers/launcher_request/outcome.rs#L54-L66 "request_service"), `request_service`). The kernel answers `ERRNO_NOENT` for a name `PendingApp::named` does not know ([`src/syscall/microkernel/spawn_instance.rs:62-66`](../../src/syscall/microkernel/spawn_instance.rs#L62-L66 "named"), `queue_by_name`), and the shell falls back to `focus_service`, which sends the focus frame to the running app ([`userland/capsule_desktop_shell/src/server/handlers/launcher_request/focus.rs:35-41`](../../userland/capsule_desktop_shell/src/server/handlers/launcher_request/focus.rs#L35-L41 "focus_service"), `focus_service`). So one row is all a one-window app needs.

### More than one window

An app that opens a new window per click, as Editor does, also needs:

- `CAPSULE_INSTANCE_ENDPOINTS` with a service and reply pair per extra window ([`userland/capsule_text_editor/Capsule.mk:10`](../../userland/capsule_text_editor/Capsule.mk#L10 "CAPSULE_INSTANCE_ENDPOINTS"), `CAPSULE_INSTANCE_ENDPOINTS`).
- No more than `INSTANCE_SLOTS`, four, extra windows: the shell looks for no more by name ([`userland/capsule_desktop_shell/src/state/instance/matcher.rs:22`](../../userland/capsule_desktop_shell/src/state/instance/matcher.rs#L22 "INSTANCE_SLOTS"), `INSTANCE_SLOTS`).
- An `InstanceEndpoint` table and a `spawn_<name>_instance` that calls `spawn_next_instance` in the mirror ([`src/userspace/capsule_text_editor/spawn.rs:28-62`](../../src/userspace/capsule_text_editor/spawn.rs#L28-L62 "spawn_next_instance"), `TEXT_EDITOR_INSTANCES`). When every slot is live, `spawn_next` hands back a running window to focus ([`src/kernel_core/process_spawn/capsule_spawn/instance/spawn.rs:52`](../../src/kernel_core/process_spawn/capsule_spawn/instance/spawn.rs#L52 "spawn_next"), `spawn_next`).
- A `PendingApp` variant ([`src/userspace/init/instance_spawn/queue.rs:29-45`](../../src/userspace/init/instance_spawn/queue.rs#L29-L45 "PendingApp"), `PendingApp`), its name in `named` ([`src/userspace/init/instance_spawn/named.rs:23-42`](../../src/userspace/init/instance_spawn/named.rs#L23-L42 "named"), `named`) and an arm in `service` ([`src/userspace/init/instance_spawn/service.rs:36-72`](../../src/userspace/init/instance_spawn/service.rs#L36-L72 "service"), `service`).

## 7. Publisher keys, signing and enrollment

By default each capsule has its own pair of publisher keys, one Ed25519 and one ML-DSA-65, named after its binary: `<bin>_publisher_ed25519` and `<bin>_publisher_mldsa65` ([`nonos-mk/capsule.mk:89-90`](../../nonos-mk/capsule.mk#L89-L90 "CAPSULE_KEY_PUB_PREFIX"), `CAPSULE_KEY_PUB_PREFIX`). The public halves are committed with the trust set, and the seeds stay in `.keys/`, out of git ([`nonos-mk/capsule.mk:62-70`](../../nonos-mk/capsule.mk#L62-L70 "NONOS_BAKED_TRUST_DIR"), `NONOS_BAKED_TRUST_DIR`). The seal issues the [NONOS ID certificate](../overview/glossary-linux-personality.md#nonos-id-certificate), signs the manifest and runs one [enrollment](../overview/glossary-dma-pool.md#enrollment) of the whole capsule set, which writes every capsule [attestation trailer](../overview/glossary-amnesic-boot.md#attestation-trailer). [Signing and publisher keys](signing-and-publisher-keys.md) walks through each step and what the kernel refuses.

To see the key names a build needs:

```sh
python3 tools/nonos-capsule-key-prefixes
```

On 2026-12-20 it prints 186 names on one line, `hello` the 69th. For a release, the release signer makes one pair per name (`tools/nonos-capsule-key-prefixes:17-19`, `CAPSULE_BIN_NAME`).

A [development image](../overview/glossary-claim-epoch.md#development-image) needs no real key. On every run, `tools/nonos-dev-image` runs the CI bootstrap in its keys-only mode, inside its copy of the tree (`tools/nonos-dev-image:117-126`, `keys`). That makes throwaway keys there, among them a pair for every capsule an include line names and a pair for each other entry of `tools/nix/capsules.json` that has none (`nonos-ci/scratch-trust-bootstrap.sh:86-109`, `NONOS_SCRATCH_KEYS_ONLY`). The seal stops at a catalogue entry without keys ([`tools/nonos_seal/capsules.py:99-100`](../../tools/nonos_seal/capsules.py#L99-L100 "require"), `require`), and signs nothing the catalogue does not list.

## 8. Build a development image and see it run

`make dev-image` builds the qemu profile development twin unless `PROFILE` names another, and `make dev-boot` boots it ([`mk/top/dev.mk:9-24`](../../mk/top/dev.mk#L9-L24 "DEV_ATTR"), `DEV_ATTR`). The twin keeps the profile features and adds the `features` list of `nonos.toml` (`nonos.toml:31-32`, `features`). An app in `microkernel-desktop-offline` is in the qemu image already. hello is not, so to try hello there, set this in `nonos.toml` for a local test:

```toml
features = ["nonos-capsule-hello"]
```

Then build and boot:

```sh
make dev-image
make dev-boot
```

Not tested in this release.

With the row from step 6 in place, type its label in a Terminal in the running image; the name is matched in any case, without spaces, `-` or `_` ([`userland/capsule_terminal/src/command/builtin/nox/open_name.rs:32-36`](../../userland/capsule_terminal/src/command/builtin/nox/open_name.rs#L32-L36 "named")). In the Terminal, `log APP-HELLO` prints the kernel console lines that name the word, for a machine with no serial port ([`userland/capsule_terminal/src/command/builtin/log.rs:18-21`](../../userland/capsule_terminal/src/command/builtin/log.rs#L18-L21 "mk_log_tail"), `mk_log_tail`).

To check the spawn without a window, run the same image headless and wait for the boot line:

```sh
nix run .#qemu -- --image target/dev/tree/target/release/qemu-dev/nonos.img --tpm \
    --headless --timeout 900 --expect 'APP-HELLO\] capsule spawned'
```

Not tested in this release.

The serial log lands in `target/qemu/serial.log` ([`tools/nonos_qemu/__main__.py:62-64`](../../tools/nonos_qemu/__main__.py#L62-L64 "TARGET"), `TARGET`). [Make targets](../build/make-targets.md) lists the other options of the runner, and [The seal](../build/seal.md) says what a development image is not.

## 9. Check it

The port, mirror and capability checks of [steps 1 to 4](shipping-an-app-declare.md) run on any machine with Python and read only the tree. The build, the proofs and the static checks:

```sh
make nonos-mk-hello
cd userland/apps_proofs && cargo test --release
nix flake check
bash nonos-ci/run-static-checks.sh
```

Not tested in this release.

[Review](../contributing/review.md) says what to put in the pull request: what you ran, with its results, and what you did not, such as a boot on real hardware.
