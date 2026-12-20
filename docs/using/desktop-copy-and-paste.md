# The desktop: Copy and paste

The second part of [The desktop](desktop.md).

All apps share one clipboard, the `clipboard` service. It holds text only, and every desktop image carries it. The keys differ from app to app:

| App | Copy | Paste |
|---|---|---|
| Terminal | `Ctrl+Shift+C`: the selection, or the line you are typing when nothing is selected | `Ctrl+V`, `Ctrl+Shift+V` or `Shift+Insert` at the prompt, first line only. While a program runs it owns `Ctrl+V`, and `Ctrl+Shift+V` pastes up to 16 KiB to it. |
| Editor | `Ctrl+C` copies the selection, or the whole document when nothing is selected. `Ctrl+X` cuts. | `Ctrl+V`, at most the first 512 bytes |
| Browser | `Ctrl+C`, `Ctrl+X` in the address bar | `Ctrl+V` in the address bar |
| Wallet | `Copy address`, `Copy the private address`, `Copy faucet address` | `Ctrl+V` into the recipient of a payment or a shield payment |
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
- The desktop shell owns two full-screen layers: the desk under every window, with the desktop icons, and the chrome over every window, with the menu bar, menus and notices.

The compositor keeps a band at the top right of the screen, inside the menu bar and in its colour, that no window can cover or imitate. It holds five small glyphs: a camera (green while the camera is on), a microphone (amber), two arrows (red while the `net.raw` of a lab build has a raw socket open, sending hand-built packets on the lab card or reading every frame it hears; no other build can light it), a screen (blue just after a screenshot) and a lock (white while a system prompt or the lock screen holds the trusted band). Each is dim grey while off, so the band is always there to look at. When the machine runs without an IOMMU, so device DMA is not confined by hardware, the bottom edge of the band is red for the whole session, and the boot splash says `device DMA not confined by hardware` in red under its attestation panel. Both read the kernel `BOOT_DMA_UNCONFINED` flag (`userland/compositor/src/frame_pacer/indicator_band.rs`, `userland/capsule_boot_splash/src/warning.rs`).

The keyboard and pointer drivers send their events to the input router. A window gets the keys while it has focus. A small set of reserved keys never reaches a window and always goes to the desktop shell: they are listed under [Keys the desktop answers](desktop.md#keys-the-desktop-answers). The app tells the window manager its geometry, and the window manager keeps the stacking the compositor draws.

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
