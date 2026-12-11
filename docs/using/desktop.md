# The desktop

How to work the NONOS desktop: the menu bar, the dock, the Launchpad, windows, the apps that ship, the few keys the desktop itself answers, and copy and paste between apps.

![The NONOS desktop: the menu bar at the top, desktop icons on the left, the dock at the bottom with the Launchpad button last](../../screenshots/desktop.png)

The screenshot does not show this commit. The places of the menu bar, the desktop icons and the dock are as described here, but it has no menu titles and no magnifier, its icons are the entries of `/` rather than of the home folder, its dock has other tiles, and it shows a battery percentage, which this commit cannot show, since its kernel gives no charge.

## The menu bar

The bar runs across the top of the screen and stays there, even over a full-screen window.

- The brand at the left end brings the dock back for a moment when a full-screen window hides it.
- Five menu titles follow it. The first is named after the app whose window has focus, or reads `Desktop` when none has. Each menu has these fixed rows:

| Menu | Rows |
|---|---|
| App name, or `Desktop` | `Focus Window` (or `Refresh Desktop`), `Show all apps`, `About this system` |
| `File` | `New Folder`, `New File`, `Open Files` |
| `View` | `Show Launchpad`, `Show Dock`, `Refresh Desktop` |
| `Go` | `Terminal`, `Browser`, `Settings` |
| `Help` | `About this system`, `Processes` |

- A menu row that opens an app brings the window of that app forward if it has one, and opens a window only when it has none.
- The status area at the right end holds, in order, the battery label, a network mark that dims while there is no DHCP lease, the magnifier, and the date and time.
- Apps may put short text labels in the tray, just left of the status area. Labels that do not fit are counted as `+N`.
- The magnifier opens the Launchpad with its search field, and closes it when it is open.
- The clock follows the time zone and the 24-hour switch in [Settings](settings.md).

The battery label never shows a charge. It reads `No battery` when the firmware declares none, and `Battery status unavailable` otherwise. The kernel never reports a percentage, because reading a battery needs an ACPI AML interpreter and the kernel does not have one.

## The dock

The dock sits at the bottom of the screen. It holds fifteen app tiles and, last, the Launchpad button.

- A click on a tile raises the window of the app, restoring it if it was minimised. If the app has no window, a new one opens and a notice says `opening a new window`.
- If nothing opens, a notice names the app and the reason, for example `did not open: no window in 30 s`, or `turned off at setup` for an app turned off during first-boot setup.
- While a full-screen window is up, the dock is hidden. Touch the bottom edge of the screen with the pointer to bring it back over the window. It hides again when the pointer leaves it. A click on the brand shows it for 1.8 seconds.

## The Launchpad

The Launchpad is a full-screen grid of everything you can start. Open it with the Launchpad button at the end of the dock, with `View` then `Show Launchpad`, or with the magnifier on the menu bar.

- Type to filter the tiles. `Enter` starts the first tile left. `Backspace` erases. `Ctrl+V` pastes the first line of the clipboard into the search.
- `Esc` clears the search, and a second `Esc` closes the Launchpad. A click on empty space closes it too.
- The mouse wheel, or the dots, turn the pages.

There are four kinds of tile:

- An app opens its window.
- A tool opens the [Terminal](terminal.md) with the command line of the tool. `pastel` runs at once; every other tool is typed at the prompt with the cursor after it, ready for its arguments.
- An installed program asks `Launch third-party app?` each time, and starts only on `Approve`.
- A `.nonos` package file waiting in `/pkgs` shows what it holds and asks you to confirm its install. See [Install a package file](marketplace-install-a-package-file.md).

![The Launchpad: a grid of app tiles and command-line tool tiles](../../screenshots/launchpad.png)

This screenshot does not show this commit either. It has no search field, it shows `Clock` and `choose` tiles that this commit does not have and other names for two media apps, and it has no Marketplace, Qwen, Video or Install tile. The tables on this page are the ones in the code.

Search matches the names of all four kinds of tile, in any case. It does not search files: use the search in [Files](files.md) for that.

## Desktop icons

The icons on the desk are the entries of the home folder, `/home/nonos`.

- A click opens an icon in the app that suits it: a folder in Files, anything else but a picture in Editor. A picture (`.png`, `.jpg`, `.jpeg`, `.bmp`, `.gif`) is handed to Image Viewer, which no image in this release carries, so a notice says `Image Viewer is not running; it has one window` instead. See [Image Viewer and Clock](apps.md#image-viewer-and-clock).
- Drag an icon onto a folder icon to move it into that folder.
- Right-click empty desk space for `New Folder` and `New File`. Right-click an icon for `Open`, `Rename` and `Delete`.
- `Delete` on a folder removes the folder and everything in it. There is no trash.

## Windows

Every app window has a title bar with its name at the left and three controls at its right end: minimise (a line), full screen (a square) and close (a cross).

- The controls have no colour until the pointer is over one. Then it is shaded, and close turns red, because closing is the one that can lose work.
- A name too long for the bar ends in `…` before the controls.
- Drag the title bar to move the window. A window cannot be dragged under the menu bar.
- Drag any edge or corner to resize: the pointer becomes a two-headed arrow over each, and the edge you hold follows it while the opposite one stays. The top edge is the thin band above the controls. The new size and place are applied together when you let go, never as a move and then a resize. A window cannot be made smaller than its app allows, or dragged above the menu bar.
- Full screen makes the window the whole width, from the foot of the menu bar to the bottom edge, over the band of the dock. Press it again to get the old size back.
- A click in a window raises it and gives it the keyboard in one step. `Alt+Tab` does the same from the keyboard (see [Keys the desktop answers](#keys-the-desktop-answers)).
- The first new window opens in the middle of the work area, between the menu bar and the dock. Each later one, in runs of five, steps down and to the right so its title bar stays reachable.

A window that hangs, or takes every key, can always be ended: press `Ctrl+Alt+Esc` to bring Processes forward and end it there.

## Apps that ship

These are the apps the dock and the Launchpad know, in dock order:

| Label | Service | What it is |
|---|---|---|
| Terminal | `app.terminal` | The shell, with tabs and jobs. See [Terminal](terminal.md). |
| Files | `app.file_manager` | The file browser. See [Files](files.md). |
| Editor | `app.text_editor` | A text and code editor. See [Everyday apps](apps.md#editor). |
| Settings | `app.settings` | The settings window. See [Settings](settings.md). |
| Processes | `app.process_manager` | Every process with its CPU, memory, capabilities and state; it can end one. See [Everyday apps](apps.md#processes). |
| About | `app.about` | The machine account of itself. See [About and its Proofs screen](desktop-copy-and-paste.md#about-and-its-proofs-screen). |
| Marketplace | `app.store` | Browse and install signed apps. See [Marketplace](marketplace.md). |
| Calculator | `app.calculator` | Arithmetic, scientific and programmer modes, and unit conversion. See [Everyday apps](apps.md#calculator). |
| Wallet | `app.nonos_wallet` | Keys and payments. See [Wallet](wallet.md). |
| Browser | `app.browser` | Web pages over the network you chose. See [The Browser](browser.md). |
| Qwen | `tool.qwen` | A chat with the local Qwen model. It is not a [capsule](../overview/glossary-boot-root-record.md#capsule): the [Linux personality](../overview/glossary-linux-personality.md#linux-personality) runs it in a window of its own. See [Local model](local-ai.md). |
| Music | `app.audio_player` | The music player, titled `Resonare`. See [Sound and media](audio.md). |
| Video | `app.video_player` | The video player. See [Sound and media](audio.md). |
| Install | `app.install` | Writes NONOS onto a disk you choose. See [Install to disk](../install/install-to-disk.md). |
| Image Viewer | `app.image_viewer` | A picture viewer that no image in this release carries. It has a Launchpad tile and no dock tile, and both the tile and an opened picture end in a notice. See [Image Viewer and Clock](apps.md#image-viewer-and-clock). |

First-boot setup can turn off eight optional groups: Browser, Wallet, the app store (Marketplace), Files, the text editor, Calculator, the media apps (Music, Video, Image Viewer), and Linux with Qwen. Setup shows the desktop, Terminal, Settings and Processes as always on, and About and Install have no switch either. Settings has no switch to turn an optional app back on in this release: the `Apps turned off at setup` field is not among the fields it lists.

The seven command-line tools also have Launchpad tiles: `grex`, `dotenv-linter`, `pastel`, `jsonxf`, `tokei`, `huniq` and `csview`. They run in the Terminal; see [Command-line tools](command-line-tools.md).

## Keys the desktop answers

These keys go to the desktop shell whatever window has focus:

| Key | What it does |
|---|---|
| `Ctrl+Alt+Esc` | Closes the Launchpad and menus, and brings Processes forward, opening it if needed. No window ever sees this chord. |
| `Ctrl+Alt+T` | Brings the Terminal forward, opening it if it is not running. The focused window never sees it; a window that grabs the keyboard keeps it, and while a prompt is up the shell ignores it. |
| `Alt+Tab` | Raises the window you used before this one and gives it the keyboard, and shows a strip of the open windows with that one ringed. Each press while the strip is up goes on to the next window, in the order they last had focus; `Shift+Alt+Tab` goes back. The strip leaves 1.2 seconds after the last press. The focused window never sees the chord, and `Tab` and `Ctrl+Tab` stay those of the window; a window that grabs the keyboard keeps it, and while a prompt is up the shell ignores it. |
| Volume Up, Volume Down | Steps the master volume by 5 out of 100 and shows a notice such as `Volume 45%`. See [Sound and media](audio.md). |
| Mute | Mutes or unmutes, and shows `Muted` or the level. |
| Power | Asks `Power off and wipe memory?`; Power Off wipes memory and turns the machine off. |

One more chord never reaches a window: `Ctrl+Alt+Space` cycles the keyboard layout inside the keyboard driver. See [Keyboard layouts](keyboard-layouts.md).

The power key asks before it powers anything off, whether it comes from a keyboard or from the ACPI power button of the machine, which the kernel turns into the same key; so does Power Off in the menu of the desktop. Confirmed, the power service runs the shutdown that wipes memory first.

The power button and the volume keys: Works on an x86_64 laptop (Intel Gemini Lake, 8 GB), maintainer hardware report, 6 October 2026; the image commit was not recorded.

Continued in [The desktop: Copy and paste](desktop-copy-and-paste.md).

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
