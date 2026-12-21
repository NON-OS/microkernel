# The desktop: Copy and paste

The second part of [The desktop](desktop.md).

All apps share one clipboard, the `clipboard` service. It holds text only, and every desktop image carries it ([`Cargo.toml:1195`](../../Cargo.toml#L1195 "clipboard")). The keys differ from app to app:

| App | Copy | Paste |
|---|---|---|
| Terminal | `Ctrl+Shift+C`: the selection, or the line you are typing when nothing is selected ([`on_ctrl.rs:37`](../../userland/capsule_terminal/src/event/on_ctrl.rs#L37 "copy_line")) | `Ctrl+V`, `Ctrl+Shift+V` or `Shift+Insert` at the prompt, first line only ([`paste_clipboard.rs:41`](../../userland/capsule_terminal/src/event/paste_clipboard.rs#L41 "first")). While a program runs it owns `Ctrl+V`, and `Ctrl+Shift+V` pastes up to 16 KiB to it ([`paste_program.rs:31`](../../userland/capsule_terminal/src/event/paste_program.rs#L31 "PASTE_MAX")). |
| Editor | `Ctrl+C` copies the selection, or the whole document when nothing is selected ([`ctrl_copy.rs:22`](../../userland/capsule_text_editor/src/editor/ctrl_copy.rs#L22 "Copy")). `Ctrl+X` cuts. | `Ctrl+V`, at most the first 512 bytes ([`ctrl_paste.rs:23`](../../userland/capsule_text_editor/src/editor/ctrl_paste.rs#L23 "512")) |
| Browser | `Ctrl+C`, `Ctrl+X` in the address bar ([`line_keys.rs:40`](../../userland/capsule_browser/src/browser/event/line_keys.rs#L40 "Copy")) | `Ctrl+V` in the address bar ([`line_keys.rs:47`](../../userland/capsule_browser/src/browser/event/line_keys.rs#L47 "Paste")) |
| Wallet | `Copy address` ([`receive.rs:44`](../../userland/capsule_wallet_nonos/src/wallet/screen/receive.rs#L44 "Copy")), `Copy the private address`, `Copy faucet address` ([`network.rs:45`](../../userland/capsule_wallet_nonos/src/wallet/screen/shield/network.rs#L45 "faucet")) | `Ctrl+V` into the recipient of a payment or a shield payment ([`key_address.rs:50`](../../userland/capsule_wallet_nonos/src/wallet/screen/pay/key_address.rs#L50 "paste")) |
| Settings, Calculator | | `Ctrl+V` or `Shift+Insert` into the field being edited; Calculator takes a number or a sum ([`on_paste.rs:17`](../../userland/capsule_calculator/src/calc/event/on_paste.rs#L17 "sum")) |
| Files, Processes, Music | | `Ctrl+V` or `Shift+Insert` into the search or filter field ([`field_paste.rs:17`](../../userland/capsule_file_manager/src/fm/field_paste.rs#L17 "filter")) |

In the Terminal, `help keys` names the Shift keys ([`help.rs:41`](../../userland/capsule_terminal/src/command/builtin/help.rs#L41 "keys")). A one-line field takes the first line of the clipboard, with the spaces around it trimmed ([`paste_line.rs:33`](../../userland/app_skeleton/src/input/text/paste_line.rs#L33 "trimmed")). Text on a web page cannot be copied: the address bar is the only part of the Browser that uses the clipboard ([`line_keys.rs:20`](../../userland/capsule_browser/src/browser/event/line_keys.rs#L20 "clipboard_copy")). Files' own `c`, `x` and `p` keys copy and move files, with a list kept inside Files, not text through the clipboard ([`event_actions.rs:34-36`](../../userland/capsule_file_manager/src/fm/event_actions.rs#L34-L36 "yank")).

The wallet copies addresses only, never a key or the recovery words ([`mod.rs:18`](../../userland/capsule_wallet_nonos/src/wallet/copy/mod.rs#L18 "never")), and its recipient field takes a paste only when it is one whole address, `0x` and 40 hex digits; anything else leaves the field unchanged ([`key_address.rs:49`](../../userland/capsule_wallet_nonos/src/wallet/screen/pay/key_address.rs#L49 "leaves")). See [Wallet](wallet.md).

What the clipboard holds, and for how long:

- The newest copy, at most 64 KiB. Every app copies text, and a new copy of text replaces the one before it ([`storage.rs:27`](../../userland/capsule_clipboard/src/state/clipboard/storage.rs#L27 "content_type"), [`copy.rs:23`](../../userland/app_skeleton/src/clients/clipboard/copy.rs#L23 "CONTENT_TYPE_TEXT")). One copy over 64 KiB is refused ([`copy.rs:27`](../../userland/capsule_clipboard/src/server/handlers/copy.rs#L27 "MAX_ENTRY_BYTES")), and the app says so: `clipboard unavailable` in Editor ([`ctrl_copy.rs:25`](../../userland/capsule_text_editor/src/editor/ctrl_copy.rs#L25 "unavailable")), `copy: clipboard unavailable` in the Terminal ([`copy_line.rs:25`](../../userland/capsule_terminal/src/event/copy_line.rs#L25 "unavailable")), `the clipboard did not take it` in the Wallet ([`mod.rs:27`](../../userland/capsule_wallet_nonos/src/wallet/copy/mod.rs#L27 "NOT_TAKEN")).
- A paste takes that copy ([`paste.rs:27`](../../userland/capsule_clipboard/src/server/handlers/paste.rs#L27 "latest_of_type")).
- Ten minutes after the last copy or paste, the clipboard empties itself ([`timer.rs:30`](../../userland/capsule_clipboard/src/state/clipboard/timer.rs#L30 "idle_timeout_ms")). No program can change that time: the request that set it is retired ([`limits.rs:22`](../../userland/capsule_clipboard/src/protocol/limits.rs#L22 "DEFAULT_IDLE_TIMEOUT_MS"), [`ops.rs:35`](../../userland/capsule_clipboard/src/protocol/ops.rs#L35 "RETIRED_OPS")).
- Memory only. The service holds IPC and Memory and nothing else, no FileSystem and no Debug, so it writes nothing to a disk or to the log ([`Capsule.mk:13`](../../userland/capsule_clipboard/Capsule.mk#L13 "CAPSULE_REQUIRED_CAPS")). What you copied is gone at power off.
- Copy, paste and clear are answered only for the program that owns the focused window, or for the desktop shell ([`need.rs:32`](../../userland/capsule_clipboard/src/server/handlers/need.rs#L32 "needs_hand"), [`router.rs:30`](../../userland/capsule_clipboard/src/server/handlers/router.rs#L30 "needs_hand"), [`at_hand.rs:22`](../../userland/capsule_clipboard/src/server/handlers/at_hand.rs#L22 "at_hand")).

## About and its Proofs screen

About is the machine account of itself. Its sidebar has seven sections: Overview, Proofs, System, Trust, Verify, Display and Licenses ([`section.rs:45-51`](../../userland/capsule_about/src/about/section.rs#L45-L51 "Overview")).

- Overview shows the version and this window admission badge. The badge reads `Verified` only when the kernel admitted the window under a proof. `Signed, no proof`, `Not admitted` and `Unknown` are never drawn as a pass ([`admission.rs:60-63`](../../userland/capsule_about/src/about/data/admission.rs#L60-L63 "Verified")).
- Proofs answers two questions in one headline: is this boot [attested](../overview/glossary-amnesic-boot.md#attestation), and does its traffic go through Tor or Nym. It reads the boot verdicts and the process table from the kernel, the chosen network from the policy store, and the latest route proof from the `attest` service ([`boot.rs:17`](../../userland/capsule_about/src/about/data/proofs/read/boot.rs#L17 "policy")).
- System shows the build, memory and uptime ([`uptime.rs:19`](../../userland/capsule_about/src/about/data/uptime.rs#L19 "read_millis")). Trust decodes the [capability word](../overview/glossary-boot-root-record.md#capability-word) the kernel recorded for this window ([`caps.rs:17`](../../userland/capsule_about/src/about/data/caps.rs#L17 "CapDescriptor")). Verify runs the checks the machine can do on itself ([`mod.rs:17`](../../userland/capsule_about/src/about/data/verify/mod.rs#L17 "evidence")). Display names the framebuffer size and whether the compositor presents through a display driver or the firmware framebuffer ([`present.rs:28-30`](../../userland/capsule_about/src/about/data/present.rs#L28-L30 "display")). Licenses holds the text of the AGPL-3.0-or-later licence the image is under, and the third-party licences ([`license.rs:20`](../../userland/capsule_about/src/about/data/license.rs#L20 "SPDX")).

The Proofs headline is one of six sentences ([`verdict.rs:22`](../../userland/capsule_about/src/about/data/proofs/words/verdict.rs#L22 "headline")):

| Headline | When |
|---|---|
| `Attested, and anonymous over the Nym mixnet` | Every check holds and the route proof says Nym carries the traffic. ([`verdict.rs:42`](../../userland/capsule_about/src/about/data/proofs/session/verdict.rs#L42 "AttestedAndAnonymous")) |
| `Attested, and anonymous over Tor` | The same, over Tor. |
| `Attested, not anonymous: the direct route shows this machine` | Every check holds, and Direct is the chosen network. ([`verdict.rs:43`](../../userland/capsule_about/src/about/data/proofs/session/verdict.rs#L43 "Exposed")) |
| `Attested; the anonymity route is not up, so nothing leaves` | Every check holds, and the chosen network is not carrying traffic yet. ([`verdict.rs:44`](../../userland/capsule_about/src/about/data/proofs/session/verdict.rs#L44 "NotEstablished")) |
| `Not attested: a check below failed` | A check is broken. ([`verdict.rs:40`](../../userland/capsule_about/src/about/data/proofs/session/verdict.rs#L40 "Broken")) |
| `Not established: something below could not be read` | A check, or the route proof, could not be read. | ([`verdict.rs:41`](../../userland/capsule_about/src/about/data/proofs/session/verdict.rs#L41 "Unknown"))

A part that could not be read is shown as unknown, never as a pass ([`proofs_verdict.rs:35`](../../userland/capsule_about/src/about/ui/screens/proofs_verdict.rs#L35 "Unknown")). About writes nothing and asks no network anything ([`mod.rs:20`](../../userland/capsule_about/src/about/data/proofs/mod.rs#L20 "network")).

## Type

The desktop sets text in the two brand faces, from nonos.software/brand. Both are under the SIL Open Font License 1.1 ([`face.rs:18`](../../userland/toolkit/src/font/ttf/face.rs#L18 "OFL")).

- Geist for everything people read, and Geist Medium for titles and the focused app name ([`face.rs:25`](../../userland/toolkit/src/font/ttf/face.rs#L25 "BOLD")).
- JetBrains Mono for data: hashes, addresses, versions, sizes and paths ([`face.rs:26`](../../userland/toolkit/src/font/ttf/face.rs#L26 "MONO")).
- A character Geist lacks, such as the wider Latin or Greek, is drawn from Noto Sans. A sign or arrow neither of those has comes from JetBrains Mono, not as a box ([`fallback.rs:30`](../../userland/toolkit/src/font/ttf/fallback.rs#L30 "face")).
- Nothing is drawn smaller than 14 px, except mono labels, which may go down to 12. Text asked for at a smaller size is drawn at that floor ([`readable.rs:25-26`](../../userland/toolkit/src/font/ttf/readable.rs#L25-L26 "MIN_UI_PX")). The text-size setting scales every size together, the floor included ([`readable.rs:39`](../../userland/toolkit/src/font/ttf/readable.rs#L39 "floor")). Settings sets it in the Text size row of Appearance ([`appearance.rs:31`](../../userland/capsule_settings/src/settings/schema/blocks/appearance.rs#L31 "FontSize"), [`field_label.rs:39`](../../userland/policy_proto/src/field_label.rs#L39 "FontSize")).
- The Terminal draws through the same faces and floor ([`line_text.rs:35`](../../userland/capsule_terminal/src/paint/line_text.rs#L35 "text_ttf_mono")).

## What draws the screen

Three capsules make the desktop, and every pixel reaches the display through the compositor ([`indicator_band.rs:17`](../../userland/compositor/src/frame_pacer/indicator_band.rs#L17 "band")).

- The compositor draws every pixel a window shows. It presents through the first display driver that answers, virtio-gpu first in the list, otherwise through the kernel copy to the UEFI framebuffer ([`displays.rs:27-28`](../../src/services/registry/displays.rs#L27-L28 "DISPLAYS")).
- The window manager keeps each window place, size, stacking order and focus. It never sees pixels ([`Capsule.mk:1-5`](../../userland/capsule_wm/Capsule.mk#L1-L5 "wm")).
- The desktop shell owns two full-screen layers: the desk under every window, with the desktop icons, and the chrome over every window, with the menu bar, menus and notices ([`layer.rs:18-19`](../../userland/capsule_desktop_shell/src/render/layer.rs#L18-L19 "desk")).

The compositor keeps a band at the top right of the screen, inside the menu bar and in its colour, that no window can cover or imitate. It holds five small glyphs: a camera (green while the camera is on), a microphone (amber), two arrows (red while the `net.raw` of a lab build has a raw socket open, sending hand-built packets on the lab card or reading every frame it hears; no other build can light it), a screen (blue just after a screenshot) and a lock (white while a system prompt or the lock screen holds the trusted band). Each is dim grey while off, so the band is always there to look at ([`indicator_band.rs:26`](../../userland/compositor/src/frame_pacer/indicator_band.rs#L26 "Off")). When the machine runs without an IOMMU, so device DMA is not confined by hardware, the bottom edge of the band is red for the whole session, and the boot splash says `device DMA not confined by hardware` in red under its attestation panel. Both read the kernel `BOOT_DMA_UNCONFINED` flag (`userland/compositor/src/frame_pacer/indicator_band.rs`, `userland/capsule_boot_splash/src/warning.rs`).

The keyboard and pointer drivers send their events to the input router ([`preempt.rs:17`](../../userland/capsule_input_router/src/route/preempt.rs#L17 "ahead")). A window gets the keys while it has focus. A small set of reserved keys never reaches a window and always goes to the desktop shell ([`preempt.rs:18`](../../userland/capsule_input_router/src/route/preempt.rs#L18 "reserved")): they are listed under [Keys the desktop answers](desktop.md#keys-the-desktop-answers). The app tells the window manager its geometry, and the window manager keeps the stacking the compositor draws ([`Capsule.mk:2`](../../userland/capsule_wm/Capsule.mk#L2 "order")).

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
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

Continued in [The desktop: where this comes from](desktop-sources.md).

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
