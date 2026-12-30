# First boot

Answer the fourteen steps of first-boot setup, in order: what each answer changes, and where it is kept.

## What starts before setup

After the boot menu, the loader checks the kernel, shows each check as it passes, opens [kernel setup](../boot/kernel-setup.md) when this machine has no saved choices, and hands over. The kernel starts the compositor and the input router, and setup runs on them before any desktop app.

Setup does not run:

- on a Recovery boot, which goes straight to the desktop with a Terminal open;
- when the disk this boot came from keeps the answers of setup, as a disk the installer wrote does: setup restores them and exits without drawing, and the kernel log says `[SETUP] kept from an earlier boot; starting the desktop`, or `opening the installer` on a boot from the `Install NØNOS` entry of the menu. The one exception is a kept consent that no longer holds: the log then says `[SETUP] kept from an earlier boot; the consent kept no longer holds, asking`, and only the Installed software step is drawn, asking `The consent on this disk no longer holds. Allow installed software again?`, before the desktop starts. A stick keeps none, so it runs setup on every boot; one that kept answers under an earlier release keeps skipping setup until the image is written to it again;
- on an image built with `install = false` in `nonos.toml`, which has no setup and no installer.

There is no separate login: the lock screen passphrase of step 5 is the login, and a boot with one set starts locked. The `login` service starts with nothing on screen, and no program in this release asks it to start or end a session.

## Keys in setup

| Key | What it does |
|---|---|
| Enter | go to the next step |
| Escape | go back to the step before; in the second typing of the lock screen passphrase, clear it and type the first again |
| Up and Down, or `k` and `j` | move in a list |
| Home and End | jump to either end of a list, except the Time zone list |
| a digit | pick that row of a list, except the Time zone list |
| Ctrl+Alt+Space | cycle the keyboard layout, at any time, in the PS/2 and the USB keyboard drivers alike |

### With no working keyboard

The rows of a list and the keys named on the last line of the screen take a click, so the pointer reaches every step. When no key has come for eight seconds ([quiet.rs](../../userland/capsule_setup_wizard/src/keyless/quiet.rs#L19 "QUIET_MS")), the Keyboard step says `No key has come from any keyboard.` and what it found: whether the built-in keyboard's controller answered, whether the USB ports are read, and an I2C keyboard the I2C driver drives or found and cannot read. The steps that take typing (your name, the computer name, the Wi-Fi passphrase and the lock screen passphrase) then show a keyboard on screen whose keys type as the keys of a keyboard do, with Shift for capitals and symbols ([grid.rs](../../userland/capsule_setup_wizard/src/keyless/grid.rs "caps")). A passphrase is shown as dots, as when typed. The first key that comes from a keyboard takes the keyboard on screen away.

## The steps

The rail on the left names the six phases the steps belong to, and the last line of the screen the keys of the step. The picture behind the text is the wallpaper `Processor night`, whichever one the desktop shows. It is read from the disk this boot came from just after the first screen appears. When it cannot be read, or there is no memory for it, the ground is plain and the steps are the same.

1. Keyboard. Six layouts: US QWERTY, UK, German, French AZERTY, Italian and Spanish, the ones the keyboard drivers have tables for. The choice takes effect when you press Enter. See [Keyboard layouts](../using/keyboard-layouts.md).
2. Time zone. Whole hours from UTC, from UTC-12 to UTC+14, for the menu bar clock. `j` or Down adds an hour, and `k` or Up takes one off.
3. Your name. The account name the Terminal shows as name@host: lowercase letters, digits, `-` and `_`, starting with a letter, 1 to 32 characters. Left empty, it is `nonos`. A refused key is named on the screen.
4. Computer name. The host in name@host: lowercase letters, digits and `-`, starting with a letter and ending with a letter or digit, up to 63 characters. Left empty, it is `nonos`.
5. Lock screen. The passphrase of the lock screen, typed, then typed again, shown as dots: at least 8 characters, at most 256 bytes, and more than spaces. Backspace on a chosen one starts over. The first time, Enter on an empty field goes to Mode, and this step comes back after it and cannot be left empty. On Install it is skipped and one typed before is dropped; the installed system asks for one at each start until one is set. Review hands it to the keyring, which keeps only an Argon2id tag of it ([`nonos_lock`](../../userland/nonos_lock/README.md)), and says so once if the keyring refused it. A boot with a passphrase set starts locked, and Super+L, the idle time and, when Settings says so, the lid lock it again. With none set, nothing locks.
6. Mode. Where this machine keeps what you do:
   - `Amnesic`, the default: RAM only. Nothing of the session is kept, and setup runs again on the next boot. The one thing setup may write to the disk this boot came from is a withdrawal: when an earlier boot kept a consent to installed software there and you turn it off, its record is overwritten with zeros.
   - `USB live`, marked `Unavailable`: cannot be chosen. It would keep an encrypted volume on the boot stick, and its screen says why it cannot: NONOS keeps state only on an NVMe, SATA or virtio disk today, and has no passphrase-keyed volume. It is the one mode that would keep the answers on the stick itself.
   - `Install to this computer`: opens the installer when setup ends. Your answers are held in memory, and the installer writes them into the [package store](../overview/glossary-linux-personality.md#store) of the disk it installs, so setup does not run there. The disk this boot came from keeps none of them: started from the stick again, NONOS is amnesic and runs setup. The installer is worked with keys alone, so until a keyboard has sent a key in setup this row is shut and says it needs a keyboard, and an Install chosen in the boot menu runs as Amnesic.
   - When [kernel setup](../boot/kernel-setup.md) keeps nothing on a disk, the Install row reads `Off` and cannot be chosen, and its help says `Kernel setup keeps nothing on a disk, so no installer starts. Restart and choose Install in the boot menu, or press K there and set What is kept to What you chose.` In kernel setup that value reads `What you chose in NØNOS`

   After the `Install NØNOS` entry of the boot menu, this step starts on Install.
7. Network. While [kernel setup](../boot/kernel-setup.md) has the network off, as it starts, no card is found and this step can only be skipped. The first row is `No network`, the default. Under it come up to six Wi-Fi networks the card has heard, strongest first. The list refreshes every 2 seconds, and `s` looks again. With a secured network that is not joined highlighted, a typed key, `s`, `r`, `j`, `k` and the digits included, starts its passphrase instead, and only Up and Down move the list.
   - Enter on an open network sends the join at once, but the join fails: the drivers' join engine refuses a network with no RSN element.
   - A secured network asks for its passphrase: 8 to 63 characters, or a 64-digit hex key, shown as dots. Tab shows it, Escape clears it, Enter joins. A join takes up to 30 seconds. A failed join says why and wipes what you typed.
   - With the Install mode chosen, `r` remembers the joined network, sealed with a key the [TPM](../overview/glossary-stark-proof.md#tpm) derives. It is kept in the stick store, and the installer does not carry it to the disk it writes, so join again from Settings once the installed system boots. An open network is never kept. When a network cannot be, the review says why after Enter.
   - The note of the step itself reads `Open and Enterprise (802.1X) networks cannot be joined.` WPA2- and WPA3-Personal networks are joined: SAE whenever the access point offers it, and a network saved as WPA3 is never joined with WPA2 (`userland/nonos_wifi_core/src/rsn/select/joinpolicy.rs`).
   - A wired card is used as soon as a cable is plugged in, without asking. On QEMU, virtio-net, e1000, e1000e, igb, RTL8139, PCnet, vmxnet3 and Tulip each got an address that way (`docs/release-evidence/0.9.3/drivers/`). The RTL8169 driver fix for [the receive fault](../drivers/ethernet/README.md#the-receive-fault) is proven on the host only, since QEMU has no model of that chip.

   On Safe Mode and Air-Gapped boots the step says `This boot runs no network: the boot menu chose it.` See [Wi-Fi and networking](../using/wifi-and-networking.md).
8. Network route. Which network the browser and the Terminal use. Downloads do not follow it: those for an install, a Qwen model or a Linux package go over [Tor](../overview/glossary-stark-proof.md#tor-network) whatever this step says, unless you ask for one to go direct.
   - `Nym mixnet`, the default: hides who you talk to, even from someone watching the whole internet. Pages load slowly.
   - `Tor`: onion routing through three relays, much faster than the mixnet. Someone watching both ends at once could match the traffic.
   - `Direct`: no anonymity network, and offered only by a development or lab build. Every site, the model mirror and your own network see the address of this machine. The wallet still reads the chain over [Nym](../overview/glossary-linux-personality.md#nym-mixnet) or Tor.

   Tor reaches `.onion` names too; Nym reaches none, so a SimpleX server on `.onion` needs Tor ([`route.rs:53-54`](../../userland/capsule_setup_wizard/src/render/screens/route.rs#L53-L54 "REACH")). A route that fails never falls back to another, and Settings changes the choice later. See [Privacy networks](../using/privacy-network.md).
9. Privacy. Three statements, with no switch:
   - Every network driver, wired, Wi-Fi or USB, sends from a random MAC address drawn at each start, never from the one the card was made with. The one exception is Hyper-V: with MAC spoofing off, the host drops a drawn address, and the driver uses the one the host assigned ([netvsc](../../userland/capsule_driver_netvsc/docs/contract.md#the-station-address)).
   - Shutdown and reboot wipe process memory, kernel stacks and held keys. The [data volume](../overview/glossary-claim-epoch.md#data-volume) key and a few other kernel statics stay. The desktop Power Off and the installers' restart run that wipe ([Device secrets and keys](../security/device-secrets-and-keys-storage.md#wiped-at-shutdown-and-reboot)).
   - NONOS has no telemetry: a capture of a booted first boot judged 2284 frames, each to a pinned peer and none a report ([privacy guarantees](../security/privacy-guarantees.md), §3 and §7).
10. Appearance. The list on the left has the 19 wallpapers, and the picture on the right is the highlighted one. A tick marks each wallpaper this machine keeps, and `Desktop` the one the desktop shows: `Chip` until you pick another. Space keeps or drops the highlighted one, except the one the desktop shows, which stays kept, `a` keeps them all, `n` keeps only the one the desktop shows, and Enter makes the highlighted one the desktop wallpaper and goes on.
11. Qwen model. Which Qwen tier the Terminal command `qwen` runs when you name none. The list starts with `None for now`, then the tiers that fit the memory of this machine, smallest first. The step starts on Qwen3 0.6B, the tier the stick carries, when it fits, and otherwise on the largest tier that fits. On an amnesic stick the model is held in memory and is gone at power off. With no NONOS disk at all, no tier is offered unless the Mode step chose Install, and the step says to choose Install for the tier an install runs. See [Local AI](../using/local-ai.md).
12. Apps. Each optional app is on until you turn it off with Space. An app turned off is not started, and a menu row or its name typed in a Terminal does not open it, but shows a notice ending `turned off at setup` ([`userland/capsule_desktop_shell/src/apps_off/open.rs:54-56`](../../userland/capsule_desktop_shell/src/apps_off/open.rs#L54-L56 "OFF_AT_SETUP")). With Linux and Qwen off, `qwen` and Linux packages do not run. Required apps are listed without a switch. On a Safe Mode boot no optional app starts, whatever this step says.
13. Installed software. `Only NØNOS software`, the default, or `Also software installed here`, which lets programs from the Marketplace run. The screen notes that this machine proves them.
14. Review. Your answers in groups, with what is kept under the answer it belongs to. The digit before an answer opens its step, and Enter or Escape there comes back: 1 to 9 for Keyboard, Time zone, Name, Computer, Mode, Wi-Fi, Wallpaper, Qwen model and Installed software. Route and Apps are shown with no digit, and the lock screen and Privacy have no line. Enter applies them and starts the desktop, or opens the installer on Install. If the settings service refused an answer, the screen names it once, after `Not applied to this session:`, or says `Nothing was applied to this session: there is no settings service` when it refused them all, and the next Enter goes on without it.

## What is kept, and where

Every answer is handed to the settings service, which applies it to this session in either mode. What reaches a disk depends on the Mode step:

| What | Path | When it is written |
|---|---|---|
| The answers: keyboard, time zone, wallpaper and the wallpapers kept, name, Qwen tier, apps turned off, computer name, network route | `/nonos/setup/answers` | Never to the disk this boot came from. Amnesic and Install hold them in memory, and the installer writes them to the disk it installs. Gone at shutdown |
| The marker that setup is done | `/nonos/setup/done` | Never to the disk this boot came from. The installer writes it beside the answers on the disk it installs |
| Consent to run installed software | `/nonos/consent/local.token` | Install, with `Also software installed here` chosen: held in memory as `/nonos/setup/consent`, and the installer writes it to the disk it installs, whose first boot restores it. The token is bound to the firmware and the boot media, so an installed disk refuses one made on the stick it came from: its first boot then shows this one screen again, on `Only NØNOS software`, and keeps the token made then. Also to the store of the disk this boot came from, where that store keeps it. It is worth nothing on another machine or under another kernel |
| A remembered Wi-Fi network | `/nonos/wifi/saved` | Install, with `r` checked and a TPM present: to the store of the disk this boot came from. The installer does not carry it |
| The lock screen passphrase | `/nonos/lock/record` | Never in the clear: the keyring keeps an Argon2id tag of it. The desktop writes the record, sealed under the machine key where there is a TPM, only on a system that keeps state; on Amnesic it is gone at shutdown |

- The answers and the marker reach the installed disk together, in the store the installer writes, and are not encrypted: the store is written to the disk as it is.
- The Wi-Fi passphrase is never written in the clear. It is shown as dots, never sent to the console, and wiped from memory on Escape, after a failed join, and once review has used it.
- Until you install, your answers are only in memory. The installer carries them to the disk it writes, so setup does not run there, and the stick keeps none: started from it again, NONOS runs setup. A stick that kept answers under an earlier release skips setup until the image is written to it again: a freshly written store holds no answers.

## When setup cannot start

Setup first waits up to 30 seconds for the store of this boot to load. If setup cannot draw at all, it writes `[SETUP] not started:` and the reason to the kernel log, and the desktop starts without it.

## After setup

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart TD
  review[Review] --> mode{Mode step}
  mode -->|Amnesic| desk[desktop]
  mode -->|Install| held[answers held in memory]
  held --> inst[installer]
  inst --> desk
```

Amnesic starts the desktop. Install holds the answers in memory for the installer, then hands the whole screen to it with no desktop behind it. If you leave the installer without installing, the desktop starts.

## See also

- [Where this comes from](first-boot-sources.md)
- [Boot modes](boot-modes.md)
- [Install to disk](install-to-disk.md)
- [The desktop](../using/desktop.md)
- [Settings](../using/settings.md)
- [Keyboard layouts](../using/keyboard-layouts.md)
