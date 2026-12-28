# First boot: where this comes from

The code behind [First boot](first-boot.md), section by section.

## The sources

- What starts before setup
  - The verdict on the screen before the handoff: `show_proofs`, [`nonos-bootloader/src/display/boot/proofs/show.rs:27-33`](../../nonos-bootloader/src/display/boot/proofs/show.rs#L27-L33 "show_proofs").
  - Setup before any desktop app, and none on Recovery: `spawn_desktop` and `skips_setup`, [`src/userspace/init/spawn_plan/wizard_plan.rs:30-41`](../../src/userspace/init/spawn_plan/wizard_plan.rs#L30-L41 "skips_setup").
  - Kept answers skip setup: `already_done` and `install_boot`, [`userland/capsule_setup_wizard/src/keep/kept.rs:30-50`](../../userland/capsule_setup_wizard/src/keep/kept.rs#L30-L50 "install_boot"); a store not loaded in a minute is asked past, and said on screen 1: `LOADING_MS`, [`userland/policy_proto/src/setup_record/store_wait.rs:28`](../../userland/policy_proto/src/setup_record/store_wait.rs#L28 "LOADING_MS").
  - No setup with `install = false`: `installFeatures`, [`tools/nix/config.nix:46`](../../tools/nix/config.nix#L46 "installFeatures").
  - The `login` service starts clear: `paint_clear`, [`userland/capsule_login/src/setup/run.rs:39-41`](../../userland/capsule_login/src/setup/run.rs#L39-L41 "paint_clear").
- Keys in setup
  - Enter and Escape: `default_key`, [`userland/capsule_setup_wizard/src/server/step.rs:21-26`](../../userland/capsule_setup_wizard/src/server/step.rs#L21-L26 "default_key").
  - Moving in a list: `list_nav`, [`userland/capsule_setup_wizard/src/server/step.rs:43-45`](../../userland/capsule_setup_wizard/src/server/step.rs#L43-L45 "list_nav").
  - Ctrl+Alt+Space: `cycle`, [`userland/capsule_driver_ps2_input/src/poll/absorb.rs:39-47`](../../userland/capsule_driver_ps2_input/src/poll/absorb.rs#L39-L47 "cycle"), [`userland/capsule_driver_usb_hid/src/hid/keyboard/push_key.rs:25-28`](../../userland/capsule_driver_usb_hid/src/hid/keyboard/push_key.rs#L25-L28 "cycle").
- The steps
  - The six phase names: `PHASE_NAMES`, [`userland/capsule_setup_wizard/src/server/order.rs:36`](../../userland/capsule_setup_wizard/src/server/order.rs#L36 "PHASE_NAMES"); each screen is a file under `userland/capsule_setup_wizard/src/render/screens/`.
  - The fourteen screens in order: `KEYBOARD` to `REVIEW`, [`userland/capsule_setup_wizard/src/server/order.rs:19-32`](../../userland/capsule_setup_wizard/src/server/order.rs#L19-L32 "REVIEW"). The lock step: `RULES`, [`userland/capsule_setup_wizard/src/render/screens/lock.rs:33-37`](../../userland/capsule_setup_wizard/src/render/screens/lock.rs#L33-L37 "RULES"); Mode first and the skip on Install: `can_defer_lock`, [`userland/capsule_setup_wizard/src/server/navigation.rs:22-24`](../../userland/capsule_setup_wizard/src/server/navigation.rs#L22-L24 "can_defer_lock"); to the keyring at Review: [`userland/capsule_setup_wizard/src/render/screens/commit.rs:53-63`](../../userland/capsule_setup_wizard/src/render/screens/commit.rs#L53-L63 "keyring"); a boot with one set starts locked: `start`, [`userland/capsule_desktop_shell/src/server/lock/start.rs:29-41`](../../userland/capsule_desktop_shell/src/server/lock/start.rs#L29-L41 "start"); nothing locks with none set: `lock_now`, [`userland/capsule_desktop_shell/src/server/lock/mod.rs:49-57`](../../userland/capsule_desktop_shell/src/server/lock/mod.rs#L49-L57 "lock_now"); asked at each start until set: [`userland/capsule_desktop_shell/src/server/lock/tick.rs:60`](../../userland/capsule_desktop_shell/src/server/lock/tick.rs#L60 "ask_first"); dropped when Install is chosen at Mode: [`userland/capsule_setup_wizard/src/server/runner.rs:74-77`](../../userland/capsule_setup_wizard/src/server/runner.rs#L74-L77 "forget"); the record kept only when the system keeps state: `PATH` and `write`, [`userland/capsule_desktop_shell/src/server/lock/keep.rs:50-56`](../../userland/capsule_desktop_shell/src/server/lock/keep.rs#L50-L56 "mk_keeping").
  - Keyboard layouts: `POLICY_LAYOUTS`, [`userland/nonos_keymap/src/policy.rs:28`](../../userland/nonos_keymap/src/policy.rs#L28 "POLICY_LAYOUTS").
  - Time zone keys: `on_key`, [`userland/capsule_setup_wizard/src/render/screens/timezone.rs:56-62`](../../userland/capsule_setup_wizard/src/render/screens/timezone.rs#L56-L62 "on_key").
  - The three modes: `MODES`, [`userland/capsule_setup_wizard/src/render/screens/mode.rs:18-40`](../../userland/capsule_setup_wizard/src/render/screens/mode.rs#L18-L40 "MODES"), and the start, on Install on an install boot and on Amnesic otherwise, `install_boot` and `mode_sel`, [`userland/capsule_setup_wizard/src/state.rs:85-105`](../../userland/capsule_setup_wizard/src/state.rs#L85-L105 "mode_sel").
  - The network list, every 2 seconds, strongest first: `POLL_MS` and `refresh`, [`userland/capsule_setup_wizard/src/network/poll.rs:39-62`](../../userland/capsule_setup_wizard/src/network/poll.rs#L39-L62 "refresh").
  - Open networks refused: `OpenNetwork`, `userland/nonos_wifi_core/src/mlme/beacon.rs:50-51`.
  - The remembered network stays behind: `gather`, [`userland/nonos_disk/src/carry/gather.rs:35-90`](../../userland/nonos_disk/src/carry/gather.rs#L35-L90 "gather").
  - Downloads over Tor: `for_installs`, [`userland/nonos_route_link/src/chosen.rs:46-48`](../../userland/nonos_route_link/src/chosen.rs#L46-L48 "for_installs").
  - The privacy statements: `FACTS`, [`userland/capsule_setup_wizard/src/render/screens/privacy.rs:12-22`](../../userland/capsule_setup_wizard/src/render/screens/privacy.rs#L12-L22 "FACTS").
  - Random MAC addresses: `draw`, [`userland/capsule_driver_e1000/src/init/station_address.rs:24-26`](../../userland/capsule_driver_e1000/src/init/station_address.rs#L24-L26 "draw"); `program`, [`userland/capsule_driver_rtl8169/src/init/mac.rs:42-44`](../../userland/capsule_driver_rtl8169/src/init/mac.rs#L42-L44 "program"); `draw`, [`userland/capsule_driver_rtl8821ce/src/station.rs:25-27`](../../userland/capsule_driver_rtl8821ce/src/station.rs#L25-L27 "draw"); and in most of the rest `apply`, [`userland/nonos_mac/src/local.rs:53`](../../userland/nonos_mac/src/local.rs#L53 "apply").
  - The starting row of the Qwen step: `default_row`, [`userland/capsule_setup_wizard/src/qwen/default.rs:78-86`](../../userland/capsule_setup_wizard/src/qwen/default.rs#L78-L86 "default_row"), and `STICK_TIER`, [`userland/capsule_model_fetch/src/need.rs:95`](../../userland/capsule_model_fetch/src/need.rs#L95 "STICK_TIER").
  - Installed software: `MODES`, [`userland/capsule_setup_wizard/src/render/screens/local_software.rs:25-40`](../../userland/capsule_setup_wizard/src/render/screens/local_software.rs#L25-L40 "MODES").
  - A refused answer named once on Review: `unsaved_told`, [`userland/capsule_setup_wizard/src/render/screens/review/key.rs:20-23`](../../userland/capsule_setup_wizard/src/render/screens/review/key.rs#L20-L23 "unsaved_told").
- What is kept, and where
  - Applied to this session: `commit`, [`userland/capsule_setup_wizard/src/render/screens/commit.rs:21`](../../userland/capsule_setup_wizard/src/render/screens/commit.rs#L21 "commit").
  - Where the answers go by mode, Install holding them in memory: `answers_for`, [`userland/capsule_setup_wizard/src/keep/choice.rs:43-49`](../../userland/capsule_setup_wizard/src/keep/choice.rs#L43-L49 "answers_for"), and `stage`, [`userland/capsule_setup_wizard/src/keep/save.rs:52-66`](../../userland/capsule_setup_wizard/src/keep/save.rs#L52-L66 "stage").
  - The installer adds the marker beside the answers: `carry`, [`userland/nonos_disk/src/carry/setup.rs:42-49`](../../userland/nonos_disk/src/carry/setup.rs#L42-L49 "carry").
  - The paths: `ANSWERS_PATH` and `DONE_PATH`, [`userland/policy_proto/src/setup_record/layout.rs:38-39`](../../userland/policy_proto/src/setup_record/layout.rs#L38-L39 "DONE_PATH"); `CONSENT_PATH`, [`userland/policy_proto/src/setup_record/consent.rs:22`](../../userland/policy_proto/src/setup_record/consent.rs#L22 "CONSENT_PATH"); asking again, [`userland/capsule_setup_wizard/src/consent/again.rs`](../../userland/capsule_setup_wizard/src/consent/again.rs); `PATH`, [`userland/nonos_wifi_client/src/saved/file.rs:21`](../../userland/nonos_wifi_client/src/saved/file.rs#L21 "PATH").
  - Answers first, marker last, in the one mode that would keep them on this disk, USB live: `save`, [`userland/capsule_setup_wizard/src/keep/save.rs:37-52`](../../userland/capsule_setup_wizard/src/keep/save.rs#L37-L52 "DONE_PATH").
  - The store written as it is: `block_device::write`, [`src/syscall/microkernel/store_write.rs:57`](../../src/syscall/microkernel/store_write.rs#L57 "write").
- When setup cannot start
  - The 30-second wait and the `[SETUP] not started:` line: `STORE_WAIT_MS` and `say`, [`userland/capsule_setup_wizard/src/keep/skip.rs:29-31`](../../userland/capsule_setup_wizard/src/keep/skip.rs#L29-L31 "STORE_WAIT_MS").
- After setup
  - Install hands the screen to the installer: `Ended::Installer` and `hand_over`, [`src/userspace/init/supervisor/after_setup.rs:43-48`](../../src/userspace/init/supervisor/after_setup.rs#L43-L48 "hand_over").
  - Leaving the installer starts the desktop: `spawn_post_wizard`, [`src/userspace/init/supervisor/after_install.rs:45-48`](../../src/userspace/init/supervisor/after_install.rs#L45-L48 "spawn_post_wizard").

## See also

- [First boot](first-boot.md)
