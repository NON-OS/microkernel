# Screenshots, Section B: the base apps

Twenty-four frames of the base apps, taken on the same development image as
[Section A](README.md), on 2026-12-15 by the clock of the virtual machine: Files, Editor, Terminal, Processes,
Calculator, Marketplace, Wallet, Browser, Music, Video, SimpleX, City and nine
panes of Settings. Apps open from the Terminal by name, as
[the desktop](../../using/desktop.md) describes; b03 shows one, `run settings`. Each frame is the virtual
display at 1920x1080, uncropped, with no metadata chunk.

> [!IMPORTANT]
> The image is the `city` development image of Section A, sha256
> `b7d972e0…5512`, built from `main` at `396bb3a06b2e`. It runs with no saved
> state, no Wi-Fi or Bluetooth radio, and throwaway keys. A frame shows what a fresh amnesic session shows.

## The frames

| File | What it shows | sha256, first 16 |
|---|---|---|
| [b01](b01-files_1920x1080-b7d972e03056.png) | Files at the root, with the details pane | `4bdaf7685d94adb1` |
| [b02](b02-editor_1920x1080-b7d972e03056.png) | Editor, an empty file beside its explorer | `ebfd0847a090e4db` |
| [b03](b03-terminal-console-max_1920x1080-b7d972e03056.jpg) | the Terminal maximised: `run settings` prints `Settings is opening` | `03e529b1b2fb5105` |
| [b04 overview](b04-procs-overview_1920x1080-b7d972e03056.png) | Processes: 63 processes, init selected | `6b27dd4363342a6f` |
| [b04 processes](b04-procs-processes_1920x1080-b7d972e03056.png) | Processes, the list with state, IPC and syscall rates | `657d3a6b14fbcc2c` |
| [b04 cpu](b04-procs-cpu_1920x1080-b7d972e03056.png) | Processes, CPU: 8 processors online, the scheduler state | `7e4d1cdb9e4e3fd1` |
| [b04 memory](b04-procs-memory_1920x1080-b7d972e03056.png) | Processes, Memory: 2683.3 MB of 7001.5 MB in use, kernel heap 81.2 MB | `d9b12bb8037d495e` |
| [b05](b05-calculator_1920x1080-b7d972e03056.png) | Calculator, Basic | `1435dda9d86e8867` |
| [b06](b06-marketplace_1920x1080-b7d972e03056.png) | Marketplace: 59 listed, Helix selected with its eleven checks | `3205b97be47bb129` |
| [b07](b07-wallet-dev_1920x1080-b7d972e03056.png) | Wallet, the first screen: create, import, restore | `e0d9658e95173648` |
| [b08](b08-browser_1920x1080-b7d972e03056.png) | Browser start page on the mixnet | `6af43c6db82f3539` |
| [b09](b09-music_1920x1080-b7d972e03056.png) | Music (Resonare), an empty library | `facfbe079f198091` |
| [b10](b10-video_1920x1080-b7d972e03056.png) | Video, an empty library | `08e14f5d99a439dc` |
| [b12](b12-simplex_1920x1080-b7d972e03056.png) | SimpleX, no chats and `no core` | `f64dceb9cdb5e256` |
| [b13](b13-city-window_1920x1080-b7d972e03056.png) | City, Work view, no agent started | `2284b3900eff80b8` |
| [b14-01](b14-01-general_1920x1080-b7d972e03056.png) | Settings, General | `69c1a6c767ad3970` |
| [b14-02](b14-02-network_1920x1080-b7d972e03056.png) | Settings, Network: Nym mixnet by default, Nym cover | `1dd4cceaee4bafc9` |
| [b14-03](b14-03-wifi_1920x1080-b7d972e03056.png) | Settings, Wi-Fi: no Wi-Fi hardware found | `b67b131a84b7296f` |
| [b14-04](b14-04-bluetooth_1920x1080-b7d972e03056.png) | Settings, Bluetooth: not running | `41b4a6fd435339f4` |
| [b14-05](b14-05-security_1920x1080-b7d972e03056.png) | Settings, Security: passphrase not set, machine key from the TPM | `325e9a7d0fe9fe53` |
| [b14-06](b14-06-appearance_1920x1080-b7d972e03056.png) | Settings, Appearance: four wallpapers kept | `a21802e000eafb50` |
| [b14-07](b14-07-accessibility_1920x1080-b7d972e03056.png) | Settings, Accessibility | `552f7f9a906de5e3` |
| [b14-09](b14-09-sound_1920x1080-b7d972e03056.png) | Settings, Sound | `34e5ac4c1233e407` |
| [b14-11](b14-11-developer_1920x1080-b7d972e03056.png) | Settings, Developer: preemptive scheduling | `02f781b324649c5f` |

Every PNG is byte for byte the frame the runner took. The Terminal frame is
re-encoded from PNG to JPEG at quality 90, as the desktop frames of Section A
are, so its hash differs from the runner record.

## What the frames say, and where it comes from

- The wallet line `The keys are made on this computer and never leave it.`, which the
  welcome now sets under its statement (the frames are taken again at the next booted run):
  [`userland/capsule_wallet_nonos/src/wallet/screen/side/welcome.rs:36`](../../../userland/capsule_wallet_nonos/src/wallet/screen/side/welcome.rs#L36 "LEAD").
- The browser start page badge `History clears at shutdown`:
  [`userland/capsule_browser/src/browser/paint/start/badge.rs:25`](../../../userland/capsule_browser/src/browser/paint/start/badge.rs#L25 "BADGE").
- The Processes status bar `NO FINDINGS`:
  [`userland/capsule_process_manager/src/pm/ui/status_bar.rs:114`](../../../userland/capsule_process_manager/src/pm/ui/status_bar.rs#L114 "NO FINDINGS").
- The Network pane rows, the route and Nym cover:
  [`userland/capsule_settings/src/settings/schema/blocks/network.rs:36`](../../../userland/capsule_settings/src/settings/schema/blocks/network.rs#L36 "Nym cover").

## Limits

- The Wi-Fi pane note reads `WPA2-Personal or open. WPA3 (SAE) cannot be
  joined.`
  ([`userland/capsule_settings/src/settings/schema/blocks/wifi.rs:30`](../../../userland/capsule_settings/src/settings/schema/blocks/wifi.rs#L30 "note")).
  The drivers do join SAE
  ([`userland/nonos_wifi_core/src/mlme/auth.rs:41`](../../../userland/nonos_wifi_core/src/mlme/auth.rs#L41 "Sae"))
  and refuse an open network, as [First boot](../../install/first-boot.md)
  says. The note is older than the drivers.
- About and Settings, Updates show the commit of the local copy of the tree
  that `nonos-dev-image` builds from, not the `main` commit: the tool commits
  its copy as `development image source`
  ([`tools/nonos_dev_image/tree.py:101`](../../../tools/nonos_dev_image/tree.py#L101 "development image source")).
  Those two panes are left out here. Settings, Privacy lists the addresses the
  machine sent to and is left out too.
- Wi-Fi and Bluetooth have no radio on this virtual machine, so their panes
  show the empty state.

## Check it yourself

Build and boot the image as [Section A](README.md#check-it-yourself) says,
then type each app name in the Terminal. To check a file here:

```
sha256sum docs/media/shots/b*
```

## See also

- [Section A: boot and desktop](README.md)
- [The desktop](../../using/desktop.md)
- [Settings](../../using/settings.md)
- [Apps](../../using/apps.md)
