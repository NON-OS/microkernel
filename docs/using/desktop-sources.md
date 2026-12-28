# The desktop: where this comes from

Where each fact on the pages of [The desktop](desktop.md) comes from in the code.

## Where this comes from

The code behind each section, at the commit in the footer.

- The menu bar
  - The five titles and their fixed rows: `APP_ITEMS` to `HELP_ITEMS` in [`userland/capsule_desktop_shell/src/render/menubar_menu/items.rs:21-26`](../../userland/capsule_desktop_shell/src/render/menubar_menu/items.rs#L21-L26 "HELP_ITEMS").
  - A menu row raises an open window before it opens one: `launch` in [`userland/capsule_desktop_shell/src/server/handlers/menubar_action.rs:48-59`](../../userland/capsule_desktop_shell/src/server/handlers/menubar_action.rs#L48-L59 "launch").
  - The status area, in order: `status` in [`userland/capsule_desktop_shell/src/render/topbar/status.rs:35-69`](../../userland/capsule_desktop_shell/src/render/topbar/status.rs#L35-L69 "status").
  - The two battery labels: `NO_BATTERY` and `UNAVAILABLE` in [`userland/capsule_desktop_shell/src/state/indicators/battery_text/label.rs:26-27`](../../userland/capsule_desktop_shell/src/state/indicators/battery_text/label.rs#L26-L27 "UNAVAILABLE").
  - The charge the ACPI service read, which the kernel passes on: `sys_battery_status` in [`src/syscall/microkernel/battery.rs:56`](../../src/syscall/microkernel/battery.rs#L56 "sys_battery_status").
- Opening apps
  - No dock and no Launchpad in any image: `desktop-dock` in [`userland/capsule_desktop_shell/Capsule.mk:33-40`](../../userland/capsule_desktop_shell/Capsule.mk#L33-L40 "desktop-dock").
  - A label typed in a Terminal opens its app: `named` in [`userland/capsule_terminal/src/command/builtin/nox/open_name.rs:32-36`](../../userland/capsule_terminal/src/command/builtin/nox/open_name.rs#L32-L36 "named"), and `launch` in [`userland/capsule_desktop_shell/src/server/handlers/launch_by_name/launch.rs:51-63`](../../userland/capsule_desktop_shell/src/server/handlers/launch_by_name/launch.rs#L51-L63 "launch").
  - The notices when nothing opens: `NO_WINDOW` and `OFF_AT_SETUP` in [`userland/capsule_desktop_shell/src/state/says/launch.rs:34-36`](../../userland/capsule_desktop_shell/src/state/says/launch.rs#L34-L36 "OFF_AT_SETUP").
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
  - The frame of the full-screen control: `full_screen` in [`userland/app_skeleton/src/runner/chrome.rs:117-120`](../../userland/app_skeleton/src/runner/chrome.rs#L117-L120 "full_screen").
  - New windows centred, then stepped in runs of five: `cascade` and `CASCADE_WRAP` in [`userland/capsule_wm/src/server/handlers/window_open/cascade.rs:22-30`](../../userland/capsule_wm/src/server/handlers/window_open/cascade.rs#L22-L30 "CASCADE_WRAP").
- Apps that ship
  - Labels, services and table order: `LAUNCHER_APPS` in [`userland/capsule_desktop_shell/src/state/apps/table.rs:23-56`](../../userland/capsule_desktop_shell/src/state/apps/table.rs#L23-L56 "LAUNCHER_APPS").
  - The eight setup switches, and what setup shows as always on: `OPTIONAL` and `REQUIRED` in [`userland/policy_proto/src/apps/table.rs:43-57`](../../userland/policy_proto/src/apps/table.rs#L43-L57 "REQUIRED").
  - No Settings field for apps turned off: `ALL_FIELDS` in [`userland/capsule_settings/src/settings/schema/all_fields.rs:24-41`](../../userland/capsule_settings/src/settings/schema/all_fields.rs#L24-L41 "ALL_FIELDS").
  - The tools the shell launches by name, `grex` first, the nine of the Terminal among them: `TOOL_APPS` in [`userland/capsule_desktop_shell/src/state/tool_apps.rs:17-29`](../../userland/capsule_desktop_shell/src/state/tool_apps.rs#L17-L29 "TOOL_APPS").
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
  - One copy of each type at a time, at most 64 KiB, emptied after ten minutes idle: `MAX_ENTRY_BYTES` and `DEFAULT_IDLE_TIMEOUT_MS` in [`userland/capsule_clipboard/src/protocol/limits.rs:22`](../../userland/capsule_clipboard/src/protocol/limits.rs#L22 "DEFAULT_IDLE_TIMEOUT_MS"), and `copy` in [`userland/capsule_clipboard/src/state/clipboard/storage.rs:24`](../../userland/capsule_clipboard/src/state/clipboard/storage.rs#L24 "copy").
  - IPC and Memory only: `CAPSULE_REQUIRED_CAPS` in [`userland/capsule_clipboard/Capsule.mk:13`](../../userland/capsule_clipboard/Capsule.mk#L13 "CAPSULE_REQUIRED_CAPS").
  - Only the owner of the focused window, or the shell, may copy, paste or clear: `needs_hand` in `route`, [`userland/capsule_clipboard/src/server/handlers/router.rs:30`](../../userland/capsule_clipboard/src/server/handlers/router.rs#L30 "needs_hand").
- About and its Proofs screen
  - The four sections: `SECTIONS` in [`userland/capsule_about/src/about/section.rs:28-43`](../../userland/capsule_about/src/about/section.rs#L28-L43 "SECTIONS").
  - The titles and the two lines under them: `verdict` in [`userland/capsule_about/src/about/data/proofs/judge/verdict.rs:104-143`](../../userland/capsule_about/src/about/data/proofs/judge/verdict.rs#L104-L143 "verdict").
  - The states, of which one alone is cyan: `State` in [`userland/capsule_about/src/about/data/proofs/judge/state.rs:21-34`](../../userland/capsule_about/src/about/data/proofs/judge/state.rs#L21-L34 "State").
  - Rollback holds only against the floor of a TPM: `rollback` in [`userland/capsule_about/src/about/data/proofs/judge/chain.rs:128-163`](../../userland/capsule_about/src/about/data/proofs/judge/chain.rs#L128-L163 "rollback").
  - The copy and the code: `text` in [`userland/capsule_about/src/about/data/proofs/evidence.rs:32-56`](../../userland/capsule_about/src/about/data/proofs/evidence.rs#L32-L56 "text") and `code` in [`userland/capsule_about/src/about/data/proofs/evidence.rs:65-79`](../../userland/capsule_about/src/about/data/proofs/evidence.rs#L65-L79 "code").
- What draws the screen
  - The compositor and its two ways to the display: `MkSurfacePresent` in [`userland/compositor/README.md:12-17`](../../userland/compositor/README.md#L12-L17 "MkSurfacePresent").
  - The window manager owns no pixels: `capsule_wm` in [`userland/capsule_wm/README.md:5-7`](../../userland/capsule_wm/README.md#L5-L7 "capsule_wm").
  - The desk and the chrome layers: `capsule_desktop_shell` in [`userland/capsule_desktop_shell/README.md:5-9`](../../userland/capsule_desktop_shell/README.md#L5-L9 "capsule_desktop_shell").
