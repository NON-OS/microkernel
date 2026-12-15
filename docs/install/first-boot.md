# First boot

Answer the fourteen steps of first-boot setup, in order: what each answer changes, and where it is kept.

## What starts before setup

After the boot menu, the loader checks the kernel, shows its proofs panel for a moment and hands over. The kernel starts the compositor and the input router, and setup runs on them before any desktop app.

Setup does not run:

- on a Recovery boot, which goes straight to the desktop with a Terminal open;
- when the disk this boot came from keeps the answers of setup, as a disk the installer wrote does: setup restores them and exits without drawing, and the kernel log says `[SETUP] kept from an earlier boot; starting the desktop`, or `opening the installer` on a boot from the `Install NØNOS` entry of the menu. A stick keeps none, so it runs setup on every boot; one that kept answers under an earlier release keeps skipping setup until the image is written to it again;
- on an image built with `install = false` in `nonos.toml`, which has no setup and no installer.

There is no separate login: the lock screen passphrase of step 5 is the login, and a boot with one set starts locked. The `login` service starts with nothing on screen, and no program in this release asks it to start or end a session.

## Keys in setup

| Key | What it does |
|---|---|
| Enter | go to the next step |
| Escape | go back to the step before |
| Up and Down, or `k` and `j` | move in a list |
| Home and End | jump to either end of a list |
| a digit | pick that row of a list |
| Ctrl+Alt+Space | cycle the keyboard layout, at any time, in the PS/2 and the USB keyboard drivers alike |

## The steps

1. Keyboard. Six layouts: US QWERTY, UK, German, French AZERTY, Italian and Spanish, the ones the keyboard drivers have tables for. The choice takes effect when you press Enter. See [Keyboard layouts](../using/keyboard-layouts.md).
2. Time zone. Whole hours from UTC, from UTC-12 to UTC+14, for the menu bar clock. `j` or Down adds an hour, and `k` or Up takes one off.
3. Your name. The account name the Terminal shows as name@host: lowercase letters, digits, `-` and `_`, starting with a letter, 1 to 32 characters. Left empty, it is `nonos`. A refused key is named on the screen.
4. Computer name. The host in name@host: lowercase letters, digits and `-`, starting with a letter and ending with a letter or digit, up to 63 characters. Left empty, it is `nonos`.
5. Lock screen. The passphrase of the lock screen, typed, then typed again, shown as stars: at least 8 characters, at most 256 bytes, and more than spaces. Backspace on a chosen one starts over. The first time, Enter on an empty field goes to Mode, and this step comes back after it and cannot be left empty. On Install it is skipped and one typed before is dropped; the installed system asks for one at each start until one is set. Review hands it to the keyring, which keeps only an Argon2id tag of it ([`nonos_lock`](../../userland/nonos_lock/README.md)), and says so once if the keyring refused it. A boot with a passphrase set starts locked, and Super+L, the idle time and, when Settings says so, the lid lock it again. With none set, nothing locks.
6. Mode. Where this machine keeps what you do:
   - `Amnesic (default)`: RAM only. Nothing is written to any disk, and setup runs again on the next boot.
   - `USB live (unavailable)`: cannot be chosen. It would keep an encrypted volume on the boot stick, and its screen says why it cannot: NONOS keeps state only on an NVMe, SATA or virtio disk today, and has no passphrase-keyed volume. It is the one mode that would keep the answers on the stick itself.
   - `Install to this computer`: opens the installer when setup ends. Your answers are held in memory, and the installer writes them into the [package store](../overview/glossary-linux-personality.md#store) of the disk it installs, so setup does not run there. The disk this boot came from keeps none of them: started from the stick again, NONOS is amnesic and runs setup.

   After the `Install NØNOS` entry of the boot menu, this step starts on Install.
7. Network. The first row is `No network (default, private)`. Under it come up to six Wi-Fi networks the card has heard, strongest first. The list refreshes every 2 seconds, and `s` looks again.
   - Enter on an open network sends the join at once, but the join fails: the drivers' join engine refuses a network with no RSN element.
   - A secured network asks for its passphrase: 8 to 63 characters, or a 64-digit hex key, shown as stars. Tab shows it, Escape clears it, Enter joins. A join takes up to 30 seconds. A failed join says why and wipes what you typed.
   - With the Install mode chosen, `r` remembers the joined network, sealed with a key the [TPM](../overview/glossary-stark-proof.md#tpm) derives. It is kept in the stick store, and the installer does not carry it to the disk it writes, so join again from Settings once the installed system boots.
   - The note of the step itself reads `Enterprise (802.1X) networks cannot be joined.` WPA2- and WPA3-Personal networks are joined: SAE whenever the access point offers it, and a network saved as WPA3 is never joined with WPA2 (`userland/nonos_wifi_core/src/rsn/select/joinpolicy.rs`).
   - A wired card is used as soon as a cable is plugged in, without asking. On QEMU, virtio-net, e1000, e1000e, igb, RTL8139, PCnet, vmxnet3 and Tulip each got an address that way (`docs/release-evidence/0.9.3/drivers/`). The RTL8169 driver fix for [the receive fault](../drivers/ethernet/README.md#the-receive-fault) is proven on the host only, since QEMU has no model of that chip.

   On Safe Mode and Air-Gapped boots the step says `This boot runs no network: the boot menu chose it.` See [Wi-Fi and networking](../using/wifi-and-networking.md).
8. Network route. Which network the browser and the Terminal use. The screen describes Qwen downloads under each choice, but they do not follow it: downloads for an install, a Qwen model or a Linux package go over [Tor](../overview/glossary-stark-proof.md#tor-network) whatever this step says, unless you ask for one download to go direct.
   - `Nym mixnet (default)`: hides who you talk to, even from someone watching the whole internet. Pages and downloads are slow.
   - `Tor`: onion routing through three relays, much faster than the mixnet. Someone watching both ends at once could match the traffic.
   - `Direct`: no anonymity network. Every site, the model mirror and your own network see the address of this machine. The wallet still reads the chain over [Nym](../overview/glossary-linux-personality.md#nym-mixnet) or Tor.

   A route that fails never falls back to another, and Settings changes the choice later. See [Privacy networks](../using/privacy-network.md).
9. Privacy. Three statements, with no switch:
   - The e1000, RTL8169 and RTL8821CE drivers send from a random MAC address drawn at each start. So do the RTL8139, virtio-net and iwlwifi drivers, which the screen does not name.
   - Shutdown and reboot wipe process memory, kernel stacks and held keys. The [data volume](../overview/glossary-claim-epoch.md#data-volume) key and a few other kernel statics stay. The desktop Power Off and the installers' restart run that wipe ([Device secrets and keys](../security/device-secrets-and-keys.md#wiped-at-shutdown-and-reboot)).
   - NONOS has no telemetry: a capture of a booted first boot judged 2284 frames, each to a pinned peer and none a report ([privacy guarantees](../security/privacy-guarantees.md), §3 and §7).
10. Appearance. Which of the four wallpapers this machine keeps, and which one the desktop shows: `Canyon neon` until you pick another. Space keeps or drops the highlighted one, `a` keeps them all, `n` keeps only the one the desktop shows, and Enter makes the highlighted one the desktop wallpaper and goes on.
11. Qwen model. Which Qwen tier the Terminal command `qwen` runs when you name none. The list starts with `None for now`, then the tiers that fit the memory of this machine, smallest first. The step starts on Qwen3 0.6B, the tier the stick carries, when it fits, and otherwise on the largest tier that fits. On an amnesic stick the model is held in memory and is gone at power off. With no NONOS disk at all, no tier is offered. See [Local AI](../using/local-ai.md).
12. Apps. Each optional app is on until you turn it off with Space. An app turned off is not started, and a menu row or its name typed in a Terminal does not open it, but shows a notice ending `turned off at setup` ([`userland/capsule_desktop_shell/src/apps_off/open.rs:54-56`](../../userland/capsule_desktop_shell/src/apps_off/open.rs#L54-L56 "OFF_AT_SETUP")). With Linux and Qwen off, `qwen` and Linux packages do not run. Required apps are listed without a switch. On a Safe Mode boot no optional app starts, whatever this step says.
13. Installed software. `Only NONOS software`, the default, or `Also software installed here`, which lets programs from the Marketplace run. The screen notes that this machine proves them.
14. Review. Your answers in a table, and lines that say what is kept. Enter applies them and starts the desktop, or opens the installer on Install. If the settings service refused an answer, the screen names it once, after `Not applied to this session:`, and the next Enter goes on without it.

## What is kept, and where

Every answer is handed to the settings service, which applies it to this session in either mode. What reaches a disk depends on the Mode step:

| What | Path | When it is written |
|---|---|---|
| The answers: keyboard, time zone, wallpaper and the wallpapers kept, name, Qwen tier, apps turned off, computer name, network route | `/nonos/setup/answers` | Never to the disk this boot came from. Amnesic and Install hold them in memory, and the installer writes them to the disk it installs. Gone at shutdown |
| The marker that setup is done | `/nonos/setup/done` | Never to the disk this boot came from. The installer writes it beside the answers on the disk it installs |
| Consent to run installed software | `/nonos/consent/local.token` | Install, with `Also software installed here` chosen: held in memory as `/nonos/setup/consent`, and the installer writes it to the disk it installs, whose first boot restores it. The token is bound to the firmware and the boot media, so an installed disk refuses one made on the stick it came from: its first boot then shows this one screen again, on `Only NONOS software`, and keeps the token made then. Also to the store of the disk this boot came from, where that store keeps it. It is worth nothing on another machine or under another kernel |
| A remembered Wi-Fi network | `/nonos/wifi/saved` | Install, with `r` checked and a TPM present: to the store of the disk this boot came from. The installer does not carry it |
| The lock screen passphrase | `/nonos/lock/record` | Never in the clear: the keyring keeps an Argon2id tag of it. The desktop writes the record, sealed under the machine key where there is a TPM, only on a system that keeps state; on Amnesic it is gone at shutdown |

- The answers and the marker reach the installed disk together, in the store the installer writes, and are not encrypted: the store is written to the disk as it is.
- The Wi-Fi passphrase is never written in the clear. It is shown as stars, never sent to the console, and wiped from memory on Escape, after a failed join, and once review has used it.
- Until you install, your answers are only in memory. The installer carries them to the disk it writes, so setup does not run there, and the stick keeps none: started from it again, NONOS runs setup. A stick that kept answers under an earlier release skips setup until the image is written to it again: a freshly written store holds no answers.

## When setup cannot start

Setup first waits up to 30 seconds for the store of this boot to load. If setup cannot draw at all, it writes `[SETUP] not started:` and the reason to the kernel log, and the desktop starts without it.

## After setup

```mermaid
flowchart TD
  review[Review] --> mode{Mode step}
  mode -->|Amnesic| desk[desktop]
  mode -->|Install| held[answers held in memory]
  held --> inst[installer]
  inst --> desk
```

Amnesic starts the desktop. Install holds the answers in memory for the installer, then hands the whole screen to it with no desktop behind it. If you leave the installer without installing, the desktop starts.

## Where this comes from

- What starts before setup
  - The proofs panel before the handoff: `show_proofs`, [`nonos-bootloader/src/display/boot/proofs/show.rs:38-52`](../../nonos-bootloader/src/display/boot/proofs/show.rs#L38-L52 "show_proofs").
  - Setup before any desktop app, and none on Recovery: `spawn_desktop` and `skips_setup`, [`src/userspace/init/spawn_plan/wizard_plan.rs:30-41`](../../src/userspace/init/spawn_plan/wizard_plan.rs#L30-L41 "skips_setup").
  - Kept answers skip setup: `already_done` and `install_boot`, [`userland/capsule_setup_wizard/src/main.rs:40-53`](../../userland/capsule_setup_wizard/src/main.rs#L40-L53 "install_boot").
  - No setup with `install = false`: `installFeatures`, [`tools/nix/config.nix:46`](../../tools/nix/config.nix#L46 "installFeatures").
  - The `login` service starts clear: `paint_clear`, [`userland/capsule_login/src/setup/run.rs:39-41`](../../userland/capsule_login/src/setup/run.rs#L39-L41 "paint_clear").
- Keys in setup
  - Enter and Escape: `default_key`, [`userland/capsule_setup_wizard/src/server/step.rs:21-26`](../../userland/capsule_setup_wizard/src/server/step.rs#L21-L26 "default_key").
  - Moving in a list: `list_nav`, [`userland/capsule_setup_wizard/src/server/step.rs:32-59`](../../userland/capsule_setup_wizard/src/server/step.rs#L32-L59 "list_nav").
  - Ctrl+Alt+Space: `cycle`, [`userland/capsule_driver_ps2_input/src/poll/absorb.rs:39-47`](../../userland/capsule_driver_ps2_input/src/poll/absorb.rs#L39-L47 "cycle"), [`userland/capsule_driver_usb_hid/src/hid/keyboard/push_key.rs:25-28`](../../userland/capsule_driver_usb_hid/src/hid/keyboard/push_key.rs#L25-L28 "cycle").
- The steps
  - The six phase names: `PHASE_NAMES`, [`userland/capsule_setup_wizard/src/server/order.rs:36`](../../userland/capsule_setup_wizard/src/server/order.rs#L36 "PHASE_NAMES"); each screen is a file under `userland/capsule_setup_wizard/src/render/screens/`.
  - The fourteen screens in order: `KEYBOARD` to `REVIEW`, [`userland/capsule_setup_wizard/src/server/order.rs:19-32`](../../userland/capsule_setup_wizard/src/server/order.rs#L19-L32 "REVIEW"). The lock step: `RULES`, [`userland/capsule_setup_wizard/src/render/screens/lock.rs:31-36`](../../userland/capsule_setup_wizard/src/render/screens/lock.rs#L31-L36 "RULES"); Mode first and the skip on Install: `can_defer_lock`, [`userland/capsule_setup_wizard/src/server/navigation.rs:22-24`](../../userland/capsule_setup_wizard/src/server/navigation.rs#L22-L24 "can_defer_lock"); to the keyring at Review: [`userland/capsule_setup_wizard/src/render/screens/commit.rs:53-63`](../../userland/capsule_setup_wizard/src/render/screens/commit.rs#L53-L63 "keyring"); a boot with one set starts locked: `start`, [`userland/capsule_desktop_shell/src/server/lock/start.rs:29-41`](../../userland/capsule_desktop_shell/src/server/lock/start.rs#L29-L41 "start"); nothing locks with none set: `lock_now`, [`userland/capsule_desktop_shell/src/server/lock/mod.rs:40-48`](../../userland/capsule_desktop_shell/src/server/lock/mod.rs#L40-L48 "lock_now"); asked at each start until set: [`userland/capsule_desktop_shell/src/server/lock/tick.rs:48-49`](../../userland/capsule_desktop_shell/src/server/lock/tick.rs#L48-L49 "ask_first"); dropped on Install: [`userland/capsule_setup_wizard/src/server/runner.rs:54-56`](../../userland/capsule_setup_wizard/src/server/runner.rs#L54-L56 "forget"); the record kept only when the system keeps state: `PATH` and `write`, [`userland/capsule_desktop_shell/src/server/lock/keep.rs:29-41`](../../userland/capsule_desktop_shell/src/server/lock/keep.rs#L29-L41 "mk_keeping").
  - Keyboard layouts: `POLICY_LAYOUTS`, [`userland/nonos_keymap/src/policy.rs:28`](../../userland/nonos_keymap/src/policy.rs#L28 "POLICY_LAYOUTS").
  - Time zone keys: `on_key`, [`userland/capsule_setup_wizard/src/render/screens/timezone.rs:42-48`](../../userland/capsule_setup_wizard/src/render/screens/timezone.rs#L42-L48 "on_key").
  - The three modes: `MODES`, [`userland/capsule_setup_wizard/src/render/screens/mode.rs:17-18`](../../userland/capsule_setup_wizard/src/render/screens/mode.rs#L17-L18 "MODES"), and the start on Install, `mode_sel`, [`userland/capsule_setup_wizard/src/state.rs:85`](../../userland/capsule_setup_wizard/src/state.rs#L85 "mode_sel").
  - The network list, every 2 seconds, strongest first: `POLL_MS` and `refresh`, [`userland/capsule_setup_wizard/src/network/poll.rs:39-62`](../../userland/capsule_setup_wizard/src/network/poll.rs#L39-L62 "refresh").
  - Open networks refused: `OpenNetwork`, `userland/nonos_wifi_core/src/mlme/beacon.rs:50-51`.
  - The remembered network stays behind: `gather`, [`userland/nonos_disk/src/carry/gather.rs:35-90`](../../userland/nonos_disk/src/carry/gather.rs#L35-L90 "gather").
  - Downloads over Tor: `for_installs`, [`userland/nonos_route_link/src/chosen.rs:46-48`](../../userland/nonos_route_link/src/chosen.rs#L46-L48 "for_installs").
  - The privacy statements: `FACTS`, [`userland/capsule_setup_wizard/src/render/screens/privacy.rs:10-18`](../../userland/capsule_setup_wizard/src/render/screens/privacy.rs#L10-L18 "FACTS").
  - Random MAC addresses: `draw`, [`userland/capsule_driver_e1000/src/init/station_address.rs:24-26`](../../userland/capsule_driver_e1000/src/init/station_address.rs#L24-L26 "draw"); `program`, [`userland/capsule_driver_rtl8169/src/init/mac.rs:39-41`](../../userland/capsule_driver_rtl8169/src/init/mac.rs#L39-L41 "program"); `draw`, [`userland/capsule_driver_rtl8821ce/src/station.rs:25-27`](../../userland/capsule_driver_rtl8821ce/src/station.rs#L25-L27 "draw"); for the drivers the screen does not name, `apply`, [`userland/nonos_mac/src/local.rs:53`](../../userland/nonos_mac/src/local.rs#L53 "apply").
  - The starting row of the Qwen step: `default_row`, [`userland/capsule_setup_wizard/src/qwen/default.rs:78-86`](../../userland/capsule_setup_wizard/src/qwen/default.rs#L78-L86 "default_row"), and `STICK_TIER`, [`userland/capsule_model_fetch/src/need.rs:95`](../../userland/capsule_model_fetch/src/need.rs#L95 "STICK_TIER").
  - Installed software: `MODES`, [`userland/capsule_setup_wizard/src/render/screens/local_software.rs:24-30`](../../userland/capsule_setup_wizard/src/render/screens/local_software.rs#L24-L30 "MODES").
  - A refused answer named once on Review: `unsaved_told`, [`userland/capsule_setup_wizard/src/render/screens/review/key.rs:18-21`](../../userland/capsule_setup_wizard/src/render/screens/review/key.rs#L18-L21 "unsaved_told").
- What is kept, and where
  - Applied to this session: `commit`, [`userland/capsule_setup_wizard/src/render/screens/commit.rs:21`](../../userland/capsule_setup_wizard/src/render/screens/commit.rs#L21 "commit").
  - Where the answers go by mode, Install holding them in memory: `answers_for`, [`userland/capsule_setup_wizard/src/keep/choice.rs:43-49`](../../userland/capsule_setup_wizard/src/keep/choice.rs#L43-L49 "answers_for"), and `stage`, [`userland/capsule_setup_wizard/src/keep/save.rs:52-66`](../../userland/capsule_setup_wizard/src/keep/save.rs#L52-L66 "stage").
  - The installer adds the marker beside the answers: `carry`, [`userland/nonos_disk/src/carry/setup.rs:42-49`](../../userland/nonos_disk/src/carry/setup.rs#L42-L49 "carry").
  - The paths: `ANSWERS_PATH` and `DONE_PATH`, [`userland/policy_proto/src/setup_record/layout.rs:38-39`](../../userland/policy_proto/src/setup_record/layout.rs#L38-L39 "DONE_PATH"); `CONSENT_PATH`, [`userland/policy_proto/src/setup_record/consent.rs:22`](../../userland/policy_proto/src/setup_record/consent.rs#L22 "CONSENT_PATH"); asking again, [`userland/capsule_setup_wizard/src/consent/again.rs`](../../userland/capsule_setup_wizard/src/consent/again.rs); `PATH`, [`userland/nonos_wifi_client/src/saved/file.rs:21`](../../userland/nonos_wifi_client/src/saved/file.rs#L21 "PATH").
  - Answers first, marker last, in the one mode that would keep them on this disk, USB live: `save`, [`userland/capsule_setup_wizard/src/keep/save.rs:37-52`](../../userland/capsule_setup_wizard/src/keep/save.rs#L37-L52 "DONE_PATH").
  - The store written as it is: `block_device::write`, [`src/syscall/microkernel/store_write.rs:53`](../../src/syscall/microkernel/store_write.rs#L53 "write").
- When setup cannot start
  - The 30-second wait and the `[SETUP] not started:` line: `STORE_WAIT_MS` and `say`, [`userland/capsule_setup_wizard/src/keep/skip.rs:29-31`](../../userland/capsule_setup_wizard/src/keep/skip.rs#L29-L31 "STORE_WAIT_MS").
- After setup
  - Install hands the screen to the installer: `Ended::Installer` and `hand_over`, [`src/userspace/init/supervisor/after_setup.rs:43-48`](../../src/userspace/init/supervisor/after_setup.rs#L43-L48 "hand_over").
  - Leaving the installer starts the desktop: `spawn_post_wizard`, [`src/userspace/init/supervisor/after_install.rs:45-48`](../../src/userspace/init/supervisor/after_install.rs#L45-L48 "spawn_post_wizard").

## See also

- [Boot modes](boot-modes.md)
- [Install to disk](install-to-disk.md)
- [The desktop](../using/desktop.md)
- [Settings](../using/settings.md)
- [Keyboard layouts](../using/keyboard-layouts.md)
