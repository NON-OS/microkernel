# capsule_settings: contracts, authority and privacy

What `capsule_settings` asks of the kernel, the interface it serves, the authority it holds and what it keeps; part of [capsule_settings](../README.md).

## Microkernel contract

- The window, input and frame loop come from `nonos_app_skeleton::run`.
- `MkIpcCall` to `policy` reads every field on open and sets one on each
  edit; on success `notify_applied` sends `desktop_shell` a notice. The
  Qwen model row is a choice among the pinned tiers (setup `qwen/labels.rs`,
  held to the pins by setup build): Left, Right and Enter step through them
  ([`src/settings/qwen_tier/`](../src/settings/qwen_tier), held by `capsule_settings_proofs`).
- Accessibility ([`src/settings/access/`](../src/settings/access)): the colour filter of each display, high
  contrast and magnifier, read and set through the ops of the shell 0x000A and
  0x0009, which take them from Settings alone and pass them to the
  compositor (NCMP 0x0010 and 0x000F). A change the compositor took is
  stored as `DisplayAccess1` to `DisplayAccess4` of the policy store, one byte
  a display, and the shell puts it back before its first frame.
- `MkDeviceList` finds the Wi-Fi adapters the device broker knows.
- `MkIpcCall` to `net.dhcp.client` reads the lease; the Wi-Fi client
  (`nonos_wifi_client`) scans, joins and remembers networks.
- `MkIpcCall` to `driver.bt_usb0` asks NBTC v1 (`nonos_bt_proto`, the
  wire format shared with the capsule) for the Bluetooth page: LINK and
  PASSKEY each poll, HEALTH, BONDS and BATTERY when the page opens, after
  a change, when the link moves and every 5 s; PAIR, SCAN, FORGET and
  ANSWER from its keys ([`src/bluetooth/`](../src/bluetooth)). The kernel holds that endpoint
  to the three Settings windows and the shell.
- `CryptoMachineKey` derives the TPM key that seals the remembered networks,
  kept through vfs at `/nonos/wifi/saved`.

## Interface contract

It serves no IPC of its own; its service and the instance endpoints
`app.settings.1` and `app.settings.2` exist so the shell can focus it and
open more windows. The `policy` service accepts writes only from these
three names and the setup wizard.

## Authority

`CAPSULE_REQUIRED_CAPS = 0x987d`:

| Bit | Capability | Purpose |
|---|---|---|
| 0x0001 | CoreExec | run user code |
| 0x0004 | Network | ask `net.dhcp.client` for the Wi-Fi lease |
| 0x0008 | IPC | policy, desktop shell, Wi-Fi client, Bluetooth driver, window services |
| 0x0010 | Memory | heap |
| 0x0020 | Crypto | the TPM machine key that seals saved Wi-Fi networks |
| 0x0040 | FileSystem | read and keep saved networks through vfs, which serves only a holder of it |
| 0x0800, 0x1000 | GraphicsDisplayQuery, GraphicsSurfaceCreate | its window |
| 0x8000 | DeviceEnum | list the Wi-Fi adapters |

No Admin: kernel-mirrored fields reach the kernel through the policy
capsule, which holds it.

## Privacy and persistence

Settings holds no state of its own beyond the window. The values live in
the policy store, which is RAM: on an amnesic boot a change made here is
gone at reboot. On an install that keeps data the policy capsule keeps the
fields `keep_of` names (`userland/policy_proto/src/settings_record/keep_of.rs`)
and puts them back after the answers of first-boot setup. Saved Wi-Fi
networks are sealed under a TPM-derived key and kept through vfs.
