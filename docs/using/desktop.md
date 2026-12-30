# The desktop

How to work the NONOS desktop: the menu bar, how apps open, windows, the apps that ship, the few keys the desktop itself answers, and copy and paste between apps.

![The NONOS desktop: the menu bar at the top, desktop icons on the left, and a dock at the bottom that no image now builds](../../screenshots/desktop.png)

The screenshot does not show this commit. The places of the menu bar and the desktop icons are as described here, but it has no menu titles, its icons are the entries of `/` rather than of the home folder, it shows a dock (see [Opening apps](#opening-apps)), and its battery label may not match the one this machine shows.

## The menu bar

The bar runs across the top of the screen and stays there, even over a full-screen window.

With a second display set to Extended in Settings (Appearance, Arrangement), the bar, its menus, its tooltips and the notices stay on the first display, drawn as on that display alone. The second display has the desktop and any window dragged onto it, but no bar. Mirrored, both displays show the bar.

Notices show at the bottom right, three at a time, the oldest at the top. More that come while three are up wait their turn, in the order they came, and each goes up for its whole time when one leaves, so a burst of notices loses none (`come_up`, [`userland/capsule_desktop_shell/src/state/toasts/wait.rs:40-57`](../../userland/capsule_desktop_shell/src/state/toasts/wait.rs#L40-L57 "come_up")). An app's notice is shown under the app's name. Control characters in it show as spaces, and words longer than a notice holds end at the last word that fits, with `…` (`clean`, [`userland/capsule_desktop_shell/src/state/toast/clean.rs:41-68`](../../userland/capsule_desktop_shell/src/state/toast/clean.rs#L41-L68 "clean")).

- The brand at the left end brings the Terminal forward, raising its window or opening one ([`userland/capsule_desktop_shell/src/server/terminal_reach.rs:40`](../../userland/capsule_desktop_shell/src/server/terminal_reach.rs#L40 "brand_press")).
- Five menu titles follow it. The first is named after the app whose window has focus, or reads `Desktop` when none has. Each menu has these fixed rows ([`userland/capsule_desktop_shell/src/render/menubar_menu/rows.rs:42-59`](../../userland/capsule_desktop_shell/src/render/menubar_menu/rows.rs#L42-L59 "GO_ITEMS")):

| Menu | Rows |
|---|---|
| App name, or `Desktop` | `Focus Window` (or `Refresh Desktop`), `About this system`, `Switch monitor input`, `Power Off` |
| `File` | `New Folder`, `New File`, `Open Files` |
| `View` | `Refresh Desktop` |
| `Go` | `Terminal`, `Browser`, `Settings` |
| `Help` | `About this system`, `Processes` |

- A menu row that opens an app brings that app window forward if it has one, and opens a window only when it has none.
- The status area at the right end holds, in order, the battery label, a speaker for the sound, a network mark that dims while there is no DHCP lease, and the date and time. The magnifier is not drawn ([`userland/capsule_desktop_shell/src/render/topbar/magnifier.rs:29-30`](../../userland/capsule_desktop_shell/src/render/topbar/magnifier.rs#L29-L30 "magnifier")).
- While Airplane mode is on in Settings, `Airplane mode` is drawn just left of the status area, `Airplane` on a bar with room for one word ([`airplane_text.rs:25`](../../userland/capsule_desktop_shell/src/state/indicators/airplane_text.rs#L25 "fitted")).
- Apps may put short text labels in the tray, just left of the status area. Labels that do not fit are counted as `+N`.
- The clock follows the time zone and the 24-hour switch in [Settings](settings.md).

The battery label shows the charge the ACPI service read, as `57%` or `57% Charging`. On its battery it adds the time left once the battery's rate has held steady for two minutes, as `57% 1 h 40 min left`, and `57% Calculating` until then; with no rate from the firmware it shows the charge alone; it reads `No battery` when the firmware declares none, and `Battery reading not available` when there is a battery whose charge cannot be read, whose firmware reports a value no battery has, or whose charge leaps further than a battery moves in the time since the last reading, until the new charge has held for five seconds. It never shows a number the firmware did not give.

When a thermal zone reaches a temperature mark the firmware set for it, the bar shows `Running hot`, with the degrees when the firmware gives them, and a notice says `Running hot. Close heavy programs or let it cool` once, each time the machine turns hot. NØNOS does not slow the processor for heat, and neither says it does.

Point at the battery icon and its tooltip says the charge and the time left in plain words: `Battery 57%, about 1 hour 40 minutes left`, `Battery 57%, charging, full in about 40 minutes`, or `Battery 8%, about 25 minutes left, low: plug in the charger`. The time is rounded, to five minutes under an hour and to ten above it, and `less than 5 minutes` at the end. While the rate has not held for two minutes the tooltip says `calculating the time left` (or `calculating the time to full`). When the firmware gives no rate, or two batteries are in use at once, the tooltip says `time left unknown` or `time to full unknown` instead of a guess.

The speaker shows the master volume: no wave at 0, one up to 50, two above it, and a cross for the waves while it is muted (`waves`, [`userland/capsule_desktop_shell/src/state/volume/speaker.rs:61-68`](../../userland/capsule_desktop_shell/src/state/volume/speaker.rs#L61-L68 "waves")). Point at it and its tooltip says `Volume 45%` or `Muted`, the words of the volume keys' notice. It follows the volume once a second, whichever app set it. Where nothing can play, the speaker is dimmed and struck through, and its tooltip says why: `No sound device` when none was found, or the audio service's reason, such as `No sound output: HDMI audio only` (`speaker`, [`userland/capsule_desktop_shell/src/state/volume/speaker.rs:41-47`](../../userland/capsule_desktop_shell/src/state/volume/speaker.rs#L41-L47 "speaker")). While the audio service does not answer there is no speaker. The audio service keeps the volume in memory only, so it is back at full and not muted at every boot (`FULL`, [`userland/audio_proto/src/volume.rs:55`](../../userland/audio_proto/src/volume.rs#L55 "FULL")).

## Opening apps

No image has a dock or a Launchpad: the shell builds both only with the Cargo feature `desktop-dock`, which [`userland/capsule_desktop_shell/Capsule.mk:33-40`](../../userland/capsule_desktop_shell/Capsule.mk#L33-L40 "desktop-dock") leaves off. `Super+Space` opens the menu bar to the keyboard instead ([`userland/capsule_desktop_shell/src/server/input/chords.rs:44-56`](../../userland/capsule_desktop_shell/src/server/input/chords.rs#L44-L56 "is_launchpad_chord")); see [Keys the desktop answers](#keys-the-desktop-answers). Apps open these ways:

- The Terminal opens by itself once you are in, past the lock screen and the live-session offer ([`userland/capsule_desktop_shell/src/server/terminal_reach.rs:25-31`](../../userland/capsule_desktop_shell/src/server/terminal_reach.rs#L25-L31 "at_login")). `Ctrl+Alt+T` or a click on the brand brings it back.
- `Go` opens Terminal, Browser and Settings, `File` then `Open Files` opens Files, `Help` then `Processes` opens Processes, and `About this system` opens Proofs ([`userland/capsule_desktop_shell/src/server/handlers/menubar_action.rs:29-41`](../../userland/capsule_desktop_shell/src/server/handlers/menubar_action.rs#L29-L41 "launch")).
- Every other app opens from the Terminal: type its label at the prompt, in any case and without spaces, `-` or `_`, such as `calculator`, `wallet`, `music` or `marketplace` ([`userland/capsule_terminal/src/command/builtin/nox/open_name.rs:32-36`](../../userland/capsule_terminal/src/command/builtin/nox/open_name.rs#L32-L36 "named")). The shell opens the app or brings its window forward, and the Terminal prints the outcome, such as `Calculator is opening` ([`userland/capsule_desktop_shell/src/server/handlers/launch_by_name/targets.rs:34-45`](../../userland/capsule_desktop_shell/src/server/handlers/launch_by_name/targets.rs#L34-L45 "is opening")).
- A name that is also a Terminal command runs the command ([`userland/capsule_terminal/src/command/builtin/nox/dispatch.rs:39`](../../userland/capsule_terminal/src/command/builtin/nox/dispatch.rs#L39 "unknown")): `install` is the package command, not the Install app ([`userland/capsule_terminal/src/command/builtin/nox/route/apps.rs:34`](../../userland/capsule_terminal/src/command/builtin/nox/route/apps.rs#L34 "install")). `open install` asks the shell for the Install app by its label ([`userland/capsule_terminal/src/command/builtin/nox/run.rs:33`](../../userland/capsule_terminal/src/command/builtin/nox/run.rs#L33 "launch_named")), and in a live session `Install NONOS` in the offer opens it too ([`userland/capsule_desktop_shell/src/server/handlers/live_prompt/click.rs:20-21`](../../userland/capsule_desktop_shell/src/server/handlers/live_prompt/click.rs#L20-L21 "INSTALLER")).
- An installed program typed by name asks `Launch third-party app?` on the screen and starts only on `Approve` ([`userland/capsule_desktop_shell/src/server/handlers/launch_by_name/installed.rs:37-38`](../../userland/capsule_desktop_shell/src/server/handlers/launch_by_name/installed.rs#L37-L38 "pending_consent")).
- If an app does not open, a notice names it and the reason, for example `turned off at setup` for an app turned off during first-boot setup ([`userland/capsule_desktop_shell/src/apps_off/open.rs:54-56`](../../userland/capsule_desktop_shell/src/apps_off/open.rs#L54-L56 "OFF_AT_SETUP")).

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
- Full screen makes the window the whole width, from the foot of the menu bar to the bottom edge. Press it again to get the old size back. With two displays extended, the whole width covers both of them.
- Plugging in a second display leaves every window where it is. A full-screen window keeps filling the first display when the second is no taller than it; beside a taller one, it fills the width of both. Pulling a display out brings the windows on it back onto the one that is left.
- On Intel graphics, a display plugged back in whose details can't be read (a broken EDID, or none), or that lists no mode NONOS can show, is lit at 1024 x 768 after about a second, and a notice says "Display details can't be read; using a safe mode". The first display moves to that size by itself; a further display on a safe mode stays dark for now.
- `Super+Left` and `Super+Right` put the window that has the keyboard on the left or right half of the work area, the same halves a new window opens on: the frame of each stands one even gap from the edges of the screen, from the menu bar and from the window on the other half ([`userland/capsule_wm/src/server/handlers/window_open/halves.rs:56-70`](../../userland/capsule_wm/src/server/handlers/window_open/halves.rs#L56-L70 "half")). A window that cannot be made that narrow stays where it is. `Super+Up` makes it full screen, as the square does. `Super+Down` undoes the last of them: out of full screen to the size it had, then out of a half to the size and place it had before the first half. A window you moved or resized by hand since it took a half stays where you put it ([`userland/app_skeleton/src/runner/snap_rule.rs:130-169`](../../userland/app_skeleton/src/runner/snap_rule.rs#L130-L169 "step")).
- Drag a window by its title bar to the left or right edge of the screen and let go there, and it takes that half; let go under the menu bar, and it goes full screen ([`snap_rule.rs:81-92`](../../userland/app_skeleton/src/runner/snap_rule.rs#L81-L92 "edge")). `Super+Down` then gives it back the size it had, where you let it go.
- Linux apps keep their own windows and do not answer `Super` and an arrow or the edge yet.
- A click in a window raises it and gives it the keyboard in one step. `Alt+Tab` does the same from the keyboard (see [Keys the desktop answers](#keys-the-desktop-answers)).
- A new window opens in a set place. The first, the Terminal at start, takes the right half of the screen, and the next app takes the left half ([`userland/capsule_wm/src/server/handlers/window_open/open_rule.rs:30-40`](../../userland/capsule_wm/src/server/handlers/window_open/open_rule.rs#L30-L40 "free_half")). With both halves taken, or for an app that needs more room than a half, a window opens centred at its own size ([`userland/app_skeleton/src/runner/half_fit.rs:40-47`](../../userland/app_skeleton/src/runner/half_fit.rs#L40-L47 "takes_half")). On a screen narrower than about 1280 pixels the first window takes the whole width instead. Nothing moves by itself when a window beside it closes.

A window that hangs, or takes every key, can always be ended: press `Ctrl+Alt+Esc` to bring Processes forward and end it there.

A window that does not keep to the rules says so in its own frame. The compositor, not the app, draws a strip along the bottom of the window under a line in the warning colour, so the app's title bar and close button stay where they were and a window over it covers the strip as it covers the window (`draw`, [`userland/compositor/src/frame_pacer/window_note.rs:188-211`](../../userland/compositor/src/frame_pacer/window_note.rs#L188-L211 "draw")). Each of these has its own line (`due`, [`userland/compositor/src/state/scene/watch.rs:68-80`](../../userland/compositor/src/state/scene/watch.rs#L68-L80 "due")):

- A window that asked to be bigger than the screen is shown cut to the screen, and gives the size it asked for and the size it is shown at.
- A window that has drawn nothing for three seconds is a plain panel that says so and names `Ctrl+Alt+Esc`, instead of an empty place that takes clicks.
- An app that sends updates faster than the screen can show them is drawn whole once a frame. What it sends past its share is answered at once, so every other window keeps answering in the same frame, and nothing it drew is missing from the screen (`commit`, [`userland/compositor/src/state/flood.rs:67-84`](../../userland/compositor/src/state/flood.rs#L67-L84 "commit")).

## Apps that ship

These are the apps the shell opens, in the order of its table ([`userland/capsule_desktop_shell/src/state/apps/table.rs:23`](../../userland/capsule_desktop_shell/src/state/apps/table.rs#L23 "LAUNCHER_APPS")):

| Label | Service | What it is |
|---|---|---|
| Terminal | `app.terminal` | The shell, with tabs and jobs. See [Terminal](terminal.md). |
| Files | `app.file_manager` | The file browser. See [Files](files.md). |
| Editor | `app.text_editor` | A text and code editor. See [Everyday apps](apps-editor.md#editor). |
| Settings | `app.settings` | The settings window. See [Settings](settings.md). |
| Processes | `app.process_manager` | Every process with its CPU, memory, capabilities and state; it can end one. See [Everyday apps](apps-processes.md#processes). |
| Proofs | `app.about` | What this boot proved, what it did not, and why. See [the Proofs window](proofs-window.md). |
| Marketplace | `app.store` | Browse and install signed apps. See [Marketplace](marketplace.md). |
| Calculator | `app.calculator` | Arithmetic, scientific and programmer modes, and unit conversion. See [Everyday apps](apps-calculator.md#calculator). |
| Wallet | `app.nonos_wallet` | Keys and payments. See [Wallet](wallet.md). |
| Browser | `app.browser` | Web pages over the network you chose. See [The Browser](browser.md). |
| Qwen | `tool.qwen` | A chat with the local Qwen model. It is not a [capsule](../overview/glossary-boot-root-record.md#capsule): the [Linux personality](../overview/glossary-linux-personality.md#linux-personality) runs it in a window of its own. See [Local model](local-ai.md). |
| Music | `app.audio_player` | The music player, titled `Resonare`. See [Sound and media](audio.md). |
| Video | `app.video_player` | The video player. See [Sound and media](audio.md). |
| SimpleX | `app.simplex` | Messages with no user identifiers. See [SimpleX Chat](simplex.md). |
| Install | `app.install` | Writes NONOS onto a disk you choose. See [Install to disk](../install/install-to-disk.md). |
| City | `app.city` | The work of the agents drawn as a city, only in images that carry it. |
| Image Viewer | `app.image_viewer` | A picture viewer that no image in this release carries. An opened picture ends in a notice. See [Image Viewer and Clock](apps.md#image-viewer-and-clock). |

First-boot setup can turn off eight optional groups: Browser, Wallet, the app store (Marketplace), Files, the text editor, Calculator, the media apps (Music, Video, Image Viewer), and Linux with Qwen. Setup shows the desktop, Terminal, Settings and Processes as always on, and About and Install have no switch either. Settings has no switch to turn an optional app back on in this release: the `Apps turned off at setup` field is not among the fields it lists.

The nine command-line tools are typed at the Terminal prompt: `grex`, `dotenv-linter`, `pastel`, `jsonxf`, `tokei`, `huniq`, `csview`, `rg` and `sd`. They run in the Terminal; see [Command-line tools](command-line-tools.md).

The kernel tells the shell at its start which tools the image carries. A tool the image leaves out is not offered: launch by name does not list or open it, and the Launchpad of a development image built with `desktop-dock` shows no tile for it ([`tools_here.rs:27-41`](../../userland/capsule_desktop_shell/src/state/tools_here.rs#L27-L41 "from_args")).

## When the screen locks

With a passphrase set, the desktop locks once the auto-lock time chosen in
Settings (5 minutes unless changed, 0 for never) passes with no input from
you. The lock screen shows the time, the date and the passphrase field over
your wallpaper, dimmed, and nothing of a window, a notification or a menu.
While Caps Lock is on and nothing else is said under the field, it says so.

- Only your own input counts: a key, the pointer, a touch. Each starts the
  count again. Nothing an app does, output, sound or a job running, starts
  it again.
- A video, a call or another app in the window you are looking at may ask to
  keep the screen awake. That keeps the screen from blanking. It holds back
  the lock only if you turned on `A playing video holds back auto-lock` in
  Settings.
- Even then it only defers the lock. The lock comes at the latest three
  auto-lock times after your last input, and never more than 30 minutes past
  the auto-lock time: 15 minutes for the 5-minute default. A long build left
  to run alone therefore ends behind the lock screen; it keeps running there.
- If the lock record cannot be read from the disk within 30 seconds, the
  screen says so and stays locked; where the field was it offers Try again
  and Power off. The lock never opens for it, and an answer that comes late
  is taken as it would have been in time
  ([`unread.rs:30`](../../userland/capsule_desktop_shell/src/state/lock/unread.rs#L30 "DEADLINE_MS")).

The rule is `AutoLock` in
[`userland/capsule_input_router/src/state/idle/auto_lock.rs`](../../userland/capsule_input_router/src/state/idle/auto_lock.rs),
held by `userland/input_proofs/src/router_auto_lock_hold_tests.rs`.

The lock says on the serial console when it comes up and when it lets go,
`[SHELL] lock screen up` and `[SHELL] lock screen: unlocked`; a wrong
passphrase, once the keyring has answered, is `[SHELL] lock screen: refused`.
The prompt that chooses a passphrase says `[SHELL] lock passphrase: asked`,
and once saved `[SHELL] lock passphrase: kept on disk`, or `kept for this boot
only` on a boot that keeps nothing. None of these lines says anything of what
was typed ([`words.rs:63-71`](../../userland/capsule_desktop_shell/src/state/lock/words.rs#L63-L71 "lock screen")).

## Keys the desktop answers

These keys go to the desktop shell whatever window has focus:

| Key | What it does |
|---|---|
| `Ctrl+Alt+Esc` | Closes the menus, and brings Processes forward, opening it if needed. No window ever sees this chord. |
| `Ctrl+Alt+T` | Brings the Terminal forward, opening it if it is not running. The focused window never sees it; a window that grabs the keyboard keeps it, and while a prompt is up the shell ignores it. |
| `Alt+Tab` | Raises the window you used before this one and gives it the keyboard, and shows a strip of the open windows with that one ringed. Each press while the strip is up goes on to the next window, in the order they last had focus; `Shift+Alt+Tab` goes back. The strip leaves 1.2 seconds after the last press. The focused window never sees the chord, and `Tab` and `Ctrl+Tab` stay with the window; a window that grabs the keyboard keeps it, and while a prompt is up the shell ignores it. |
| `Super+Space` | Opens the first menu of the menu bar with its first row ringed, or closes the menu bar if a menu is open. While a menu is open the shell holds the keys: `Left` and `Right` go to the menu beside, `Up`, `Down`, `Home` and `End` move the ring over the rows, `Enter` or `Space` does what the ringed row says, and `Esc` closes the menu ([`userland/capsule_desktop_shell/src/server/handlers/menubar_key.rs`](../../userland/capsule_desktop_shell/src/server/handlers/menubar_key.rs)). Moving the pointer gives the rows back to the pointer. |
| `Super+L` | Locks the screen at once. No window sees it. |
| `Super+Left`, `Super+Right` | Puts the window that has the keyboard on the left or right half of the screen. No window sees the chord; with `Shift`, `Ctrl` or `Alt` held too, the arrow stays with the window, and while a prompt is up the shell ignores it ([`chord.rs:120`](../../userland/capsule_input_router/src/route/chord.rs#L120 "snap_side")). With no app window focused it does nothing ([`snap_key.rs:32`](../../userland/capsule_desktop_shell/src/server/handlers/snap_key.rs#L32 "snap")). |
| `Super+Up`, `Super+Down` | Makes that window full screen, and puts back the size it had before; see [Windows](#windows). |
| `Ctrl+Alt+Delete` | Opens `Secure attention`, which only the system can show, from which the screen can be hidden; pressed again on the hidden screen, it shows the desktop again. No window sees it ([`attention.rs:37`](../../userland/capsule_desktop_shell/src/state/attention.rs#L37 "chord")). |
| Volume Up, Volume Down | Steps the master volume by 5 out of 100 and shows a notice such as `Volume 45%`. See [Sound and media](audio.md). |
| Mute | Mutes or unmutes, and shows `Muted` or the level. |
| Power | Asks `Power off and wipe memory?`; Power Off wipes memory and turns the machine off. On the lock screen it asks the same, over the lock. |
| Sleep | Shows `NØNOS does not sleep; it stays on` ([`system_key.rs:66`](../../userland/capsule_desktop_shell/src/state/system_key.rs#L66 "SLEEP_NOT_SUPPORTED")). |
| Lid closed, lid opened | Closing the lid turns the screen off and shows `Lid closed: screen off, computer still running`. NØNOS has no sleep, so the computer keeps running. Opening the lid brings the screen back with every window where it was, and shows the same notice again. With `Lock when the lid closes` on in Settings and a passphrase set, the screen is locked first. |

One more chord never reaches a window: `Ctrl+Alt+Space` cycles the keyboard layout inside the keyboard driver. See [Keyboard layouts](keyboard-layouts.md).

The power key asks before it powers anything off, and asks the same over the locked screen, where the question then takes every key and press until it is answered ([`check.rs:76`](../../userland/capsule_desktop_shell/src/server/lock/check.rs#L76 "Power")), whether it comes from a keyboard or from the machine ACPI power button, which the kernel turns into the same key; so does Power Off in the desktop menu. Confirmed, the power service runs the shutdown that wipes memory first.

The power button and the volume keys: Works on an x86_64 laptop (Intel Gemini Lake, 8 GB), hardware report of 6 October 2026; the image commit was not recorded.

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
