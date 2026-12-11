# The desktop: Copy and paste

The second part of [The desktop](desktop.md).

All apps share one clipboard, the `clipboard` service. It holds text only, and every desktop image carries it. The keys differ from app to app:

| App | Copy | Paste |
|---|---|---|
| Terminal | `Ctrl+Shift+C`: the selection, or the line you are typing when nothing is selected | `Ctrl+V`, `Ctrl+Shift+V` or `Shift+Insert` at the prompt, first line only. While a program runs it owns `Ctrl+V`, and `Ctrl+Shift+V` pastes up to 16 KiB to it. |
| Editor | `Ctrl+C` copies the selection, or the whole document when nothing is selected. `Ctrl+X` cuts. | `Ctrl+V`, at most the first 512 bytes |
| Browser | `Ctrl+C`, `Ctrl+X` in the address bar | `Ctrl+V` in the address bar |
| Wallet | `Copy address`, `Copy the private address`, `Copy faucet address` | `Ctrl+V` into the recipient of a payment or a shield payment |
| Launchpad | | `Ctrl+V` into the search |
| Settings, Calculator | | `Ctrl+V` or `Shift+Insert` into the field being edited; Calculator takes a number or a sum |
| Files, Processes, Music | | `Ctrl+V` or `Shift+Insert` into the search or filter field |

In the Terminal, `help keys` names the Shift keys. A one-line field takes the first line of the clipboard, with the spaces around it trimmed. Text on a web page cannot be copied: the address bar is the only part of the Browser that uses the clipboard. Files' own `c`, `x` and `p` keys copy and move files, with a list kept inside Files, not text through the clipboard.

The wallet copies addresses only, never a key or the recovery words, and its recipient field takes a paste only when it is one whole address, `0x` and 40 hex digits; anything else leaves the field unchanged. See [Wallet](wallet.md).

What the clipboard holds, and for how long:

- The last 16 copies, at most 64 KiB each and 256 KiB together. A new copy that would pass 16 copies or 256 KiB pushes out the oldest. One copy over 64 KiB is refused, and the app says so: `clipboard unavailable` in Editor, `copy: clipboard unavailable` in the Terminal, `the clipboard did not take it` in the Wallet.
- A paste always takes the newest copy. The older ones stay in the service, but no app in this release lets you pick one.
- Ten minutes after the last copy or paste, the clipboard empties itself. The service can be told another time, but no program in the image does that, so ten minutes always applies.
- Memory only. The service holds IPC and Memory and nothing else, no FileSystem and no Debug, so it writes nothing to a disk or to the log. What you copied is gone at power off.
- It does not ask who is reading. Any program that can send it a message can paste what you copied, so copy nothing secret you would not show every running program.

## About and its Proofs screen

About is the machine account of itself. Its sidebar has seven sections: Overview, Proofs, System, Trust, Verify, Display and Licenses.

- Overview shows the version and this window admission badge. The badge reads `Verified` only when the kernel admitted the window under a proof. `Signed, no proof`, `Not admitted` and `Unknown` are never drawn as a pass.
- Proofs answers two questions in one headline: is this boot [attested](../overview/glossary-amnesic-boot.md#attestation), and does its traffic go through Tor or Nym. It reads the boot verdicts and the process table from the kernel, the chosen network from the policy store, and the latest route proof from the `attest` service.
- System shows the build, memory and uptime. Trust decodes the [capability word](../overview/glossary-boot-root-record.md#capability-word) the kernel recorded for this window. Verify runs the checks the machine can do on itself. Display names the framebuffer size and whether the compositor presents through virtio-gpu or the firmware framebuffer. Licenses holds the text of the AGPL-3.0-or-later licence the image is under, and the third-party licences.

The Proofs headline is one of six sentences:

| Headline | When |
|---|---|
| `Attested, and anonymous over the Nym mixnet` | Every check holds and the route proof says Nym carries the traffic. |
| `Attested, and anonymous over Tor` | The same, over Tor. |
| `Attested, not anonymous: the direct route shows this machine` | Every check holds, and Direct is the chosen network. |
| `Attested; the anonymity route is not up, so nothing leaves` | Every check holds, and the chosen network is not carrying traffic yet. |
| `Not attested: a check below failed` | A check is broken. |
| `Not established: something below could not be read` | A check, or the route proof, could not be read. |

A part that could not be read is shown as unknown, never as a pass. About writes nothing and asks no network anything.

## Type

The desktop sets text in the two brand faces, from nonos.software/brand. Both are under the SIL Open Font License 1.1.

- Geist for everything people read, and Geist Medium for titles and the focused app name.
- JetBrains Mono for data: hashes, addresses, versions, sizes and paths.
- A character Geist lacks, such as the wider Latin or Greek, is drawn from Noto Sans. A sign or arrow neither of those has comes from JetBrains Mono, not as a box.
- Nothing is drawn smaller than 14 px, except mono labels, which may go down to 12. Text asked for at a smaller size is drawn at that floor. The text-size setting scales every size together, the floor included. Settings has no row for it yet.
- The Terminal draws through the same faces and floor.

## What draws the screen

Three capsules make the desktop, and every pixel reaches the display through the compositor.

- The compositor draws every pixel a window shows. It presents through the virtio-gpu driver when one answers, otherwise through the kernel copy to the UEFI framebuffer.
- The window manager keeps each window place, size, stacking order and focus. It never sees pixels.
- The desktop shell owns two full-screen layers: the desk under every window, with the desktop icons, and the chrome over every window, with the menu bar, the dock, the Launchpad, menus and notices.

The compositor keeps a band at the top right of the screen, inside the menu bar and in its colour, that no window can cover or imitate. It holds five small glyphs: a camera (green while the camera is on), a microphone (amber), two arrows (red while the `net.raw` of a lab build has a raw socket open, sending hand-built packets on the lab card or reading every frame it hears; no other build can light it), a screen (blue just after a screenshot) and a lock (white while a system prompt or the lock screen holds the trusted band). Each is dim grey while off, so the band is always there to look at. When the machine runs without an IOMMU, so device DMA is not confined by hardware, the bottom edge of the band is red for the whole session, and the boot splash says `device DMA not confined by hardware` in red under its attestation panel. Both read the kernel `BOOT_DMA_UNCONFINED` flag (`userland/compositor/src/frame_pacer/indicator_band.rs`, `userland/capsule_boot_splash/src/warning.rs`).

The keyboard and pointer drivers send their events to the input router. A window gets the keys while it has focus. A small set of reserved keys never reaches a window and always goes to the desktop shell: they are listed under [Keys the desktop answers](desktop.md#keys-the-desktop-answers). The app tells the window manager its geometry, and the window manager keeps the stacking the compositor draws.

```mermaid
flowchart LR
    drivers["keyboard and pointer drivers"] --> router["input router"]
    router -->|"reserved keys"| shell["desktop shell"]
    router -->|"focus"| app["app window"]
    app -->|"geometry"| wm["window manager"]
    wm -->|"stacking"| compositor["compositor"]
    app -->|"pixels"| compositor
    shell --> compositor
    compositor --> display["display"]
```

## Where this comes from

The code behind each section, at the commit in the footer.

- The menu bar
  - The five titles and their fixed rows: `APP_ITEMS` to `HELP_ITEMS` in [`userland/capsule_desktop_shell/src/render/menubar_menu/items.rs:21-26`](../../userland/capsule_desktop_shell/src/render/menubar_menu/items.rs#L21-L26 "HELP_ITEMS").
  - A menu row raises an open window before it opens one: `launch` in [`userland/capsule_desktop_shell/src/server/handlers/menubar_action.rs:48-59`](../../userland/capsule_desktop_shell/src/server/handlers/menubar_action.rs#L48-L59 "launch").
  - The status area, in order: `status` in [`userland/capsule_desktop_shell/src/render/topbar/status.rs:35-69`](../../userland/capsule_desktop_shell/src/render/topbar/status.rs#L35-L69 "status").
  - The two battery labels: `NO_BATTERY` and `UNAVAILABLE` in [`userland/capsule_desktop_shell/src/state/indicators/battery_text/label.rs:26-27`](../../userland/capsule_desktop_shell/src/state/indicators/battery_text/label.rs#L26-L27 "UNAVAILABLE").
  - No percentage without an AML interpreter: `sys_battery_status` in [`src/syscall/microkernel/battery.rs:54-63`](../../src/syscall/microkernel/battery.rs#L54-L63 "sys_battery_status").
- The dock
  - Fifteen dock tiles, Image Viewer left off: `DOCK_APPS` in [`userland/capsule_desktop_shell/src/state/apps/table.rs:50-56`](../../userland/capsule_desktop_shell/src/state/apps/table.rs#L50-L56 "DOCK_APPS").
  - The notices when nothing opens: `NO_WINDOW` and `OFF_AT_SETUP` in [`userland/capsule_desktop_shell/src/state/says/launch.rs:34-36`](../../userland/capsule_desktop_shell/src/state/says/launch.rs#L34-L36 "OFF_AT_SETUP").
  - The brand shows the dock for 1800 ms: `BRAND_REVEAL_MS` in [`userland/capsule_desktop_shell/src/state/taskbar/dock_rule.rs:39`](../../userland/capsule_desktop_shell/src/state/taskbar/dock_rule.rs#L39 "BRAND_REVEAL_MS").
- The Launchpad
  - The four kinds of tile: `launch` in [`userland/capsule_desktop_shell/src/server/handlers/launchpad.rs:73-75`](../../userland/capsule_desktop_shell/src/server/handlers/launchpad.rs#L73-L75 "launch").
  - The package file prompt: `begin` in [`userland/capsule_desktop_shell/src/server/handlers/pkg_install.rs:21-27`](../../userland/capsule_desktop_shell/src/server/handlers/pkg_install.rs#L21-L27 "begin").
  - Search over the name of every tile, in any case: `rebuild` in [`userland/capsule_desktop_shell/src/render/launchpad/view.rs:35-58`](../../userland/capsule_desktop_shell/src/render/launchpad/view.rs#L35-L58 "rebuild").
- Desktop icons
  - The desk lists the home folder: `HOME` in [`userland/capsule_desktop_shell/src/server/desktop/home.rs:28`](../../userland/capsule_desktop_shell/src/server/desktop/home.rs#L28 "HOME").
  - A folder goes with everything in it: `RECURSIVE` in [`userland/capsule_desktop_shell/src/vfs_client/remove.rs:31-33`](../../userland/capsule_desktop_shell/src/vfs_client/remove.rs#L31-L33 "RECURSIVE").
- Type
  - The faces: `BODY`, `BOLD`, `MONO` and `WIDE` in `userland/toolkit/src/font/ttf/face.rs`.
  - The order a missing character is looked for in: `face_for` in `userland/toolkit/src/font/ttf/fallback.rs`.
  - The floors: `MIN_UI_PX` and `MIN_MONO_PX` in `userland/toolkit/src/font/ttf/readable.rs`.
- Windows
  - The three title bar buttons: `DecorationHit` in [`userland/toolkit/src/decorations/hit_test.rs:23-32`](../../userland/toolkit/src/decorations/hit_test.rs#L23-L32 "DecorationHit").
  - A resize applied on release: `ResizeTo` from `release` in [`userland/app_skeleton/src/runner/drag/press.rs:62-74`](../../userland/app_skeleton/src/runner/drag/press.rs#L62-L74 "release").
  - The frame of the full-screen control: `full_screen` in [`userland/app_skeleton/src/runner/chrome.rs:118-121`](../../userland/app_skeleton/src/runner/chrome.rs#L118-L121 "full_screen").
  - New windows centred, then stepped in runs of five: `cascade` and `CASCADE_WRAP` in [`userland/capsule_wm/src/server/handlers/window_open/cascade.rs:22-30`](../../userland/capsule_wm/src/server/handlers/window_open/cascade.rs#L22-L30 "CASCADE_WRAP").
- Apps that ship
  - Labels, services and dock order: `LAUNCHER_APPS` in [`userland/capsule_desktop_shell/src/state/apps/table.rs:23-56`](../../userland/capsule_desktop_shell/src/state/apps/table.rs#L23-L56 "LAUNCHER_APPS").
  - The eight setup switches, and what setup shows as always on: `OPTIONAL` and `REQUIRED` in [`userland/policy_proto/src/apps/table.rs:43-57`](../../userland/policy_proto/src/apps/table.rs#L43-L57 "REQUIRED").
  - No Settings field for apps turned off: `ALL_FIELDS` in [`userland/capsule_settings/src/settings/schema/all_fields.rs:24-41`](../../userland/capsule_settings/src/settings/schema/all_fields.rs#L24-L41 "ALL_FIELDS").
  - The seven tools, `grex` first: [`userland/capsule_settings/src/settings/schema/all_fields.rs:24-30`](../../userland/capsule_settings/src/settings/schema/all_fields.rs#L24-L30 "ALL_FIELDS").
- Keys the desktop answers
  - `Ctrl+Alt+T` to the shell over focus: `is_terminal_chord` in `userland/capsule_input_router/src/route/chord.rs`; never over a prompt: `opens_terminal` in `userland/capsule_desktop_shell/src/state/trusted_rule.rs`.
  - `Ctrl+Alt+Esc` held back from every window: `is_reserved_chord` in [`userland/capsule_input_router/src/route/chord.rs:50-52`](../../userland/capsule_input_router/src/route/chord.rs#L50-L52 "is_reserved_chord").
  - Mute, volume and power keys sent to the shell: `is_shell_key` in [`userland/capsule_input_router/src/route/shell_keys.rs:42-50`](../../userland/capsule_input_router/src/route/shell_keys.rs#L42-L50 "is_shell_key").
  - The ACPI power button posted as the Power key: `KEYCODE_POWER` in `src/arch/x86_64/acpi/power_button/deliver.rs`.
  - The confirmation of the Power key and its request: `ask` in [`userland/capsule_desktop_shell/src/server/handlers/power_off.rs:33`](../../userland/capsule_desktop_shell/src/server/handlers/power_off.rs#L33 "ask"), served by `power.off` in [`userland/capsule_power/src/off/mod.rs:38`](../../userland/capsule_power/src/off/mod.rs#L38 "requested").
- Copy and paste
  - In every desktop image: `nonos-capsule-clipboard` in the `microkernel-desktop-offline` list of `Cargo.toml`.
  - The Shift keys of the Terminal: `clip_key` in [`userland/capsule_terminal/src/event/clip.rs:24`](../../userland/capsule_terminal/src/event/clip.rs#L24 "clip_key").
  - A one-line field takes the first line, trimmed: `first_line` in [`userland/app_skeleton/src/input/text/paste_line.rs:35-37`](../../userland/app_skeleton/src/input/text/paste_line.rs#L35-L37 "first_line").
  - The wallet takes one whole address only: `pasted` in [`userland/capsule_wallet_nonos/src/wallet/event/address_text.rs:33-35`](../../userland/capsule_wallet_nonos/src/wallet/event/address_text.rs#L33-L35 "pasted").
  - 16 copies, 64 KiB each, 256 KiB in all, ten minutes idle: `MAX_DEPTH` to `DEFAULT_IDLE_TIMEOUT_MS` in [`userland/capsule_clipboard/src/protocol/limits.rs:22`](../../userland/capsule_clipboard/src/protocol/limits.rs#L22 "DEFAULT_IDLE_TIMEOUT_MS").
  - IPC and Memory only: `CAPSULE_REQUIRED_CAPS` in [`userland/capsule_clipboard/Capsule.mk:13`](../../userland/capsule_clipboard/Capsule.mk#L13 "CAPSULE_REQUIRED_CAPS").
  - No check on who reads: `route` in [`userland/capsule_clipboard/src/server/handlers/router.rs:25`](../../userland/capsule_clipboard/src/server/handlers/router.rs#L25 "route").
- About and its Proofs screen
  - The seven sections: `SECTIONS` in [`userland/capsule_about/src/about/section.rs:32`](../../userland/capsule_about/src/about/section.rs#L32 "SECTIONS").
  - The six headlines: `headline` in [`userland/capsule_about/src/about/data/proofs/words/verdict.rs:22-29`](../../userland/capsule_about/src/about/data/proofs/words/verdict.rs#L22-L29 "headline").
  - Unknown never drawn as a pass: `Mark` in [`userland/capsule_about/src/about/data/proofs/session/verdict.rs:37-48`](../../userland/capsule_about/src/about/data/proofs/session/verdict.rs#L37-L48 "headline").
- What draws the screen
  - The compositor and its two ways to the display: `MkSurfacePresent` in [`userland/compositor/README.md:12-17`](../../userland/compositor/README.md#L12-L17 "MkSurfacePresent").
  - The window manager owns no pixels: `capsule_wm` in [`userland/capsule_wm/README.md:5-7`](../../userland/capsule_wm/README.md#L5-L7 "capsule_wm").
  - The desk and the chrome layers: `capsule_desktop_shell` in [`userland/capsule_desktop_shell/README.md:5-9`](../../userland/capsule_desktop_shell/README.md#L5-L9 "capsule_desktop_shell").

## See also

- [Everyday apps](apps.md)
- [Terminal](terminal.md)
- [Files](files.md)
- [Settings](settings.md)
- [Marketplace](marketplace.md)
- [Keyboard layouts](keyboard-layouts.md)
- [Sound and media](audio.md)
- [Capsule isolation](../security/capsule-isolation.md)
- [STARK attestation](../security/stark-attestation.md)
- [Display drivers](../drivers/display.md)
