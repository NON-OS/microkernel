# Everyday apps

How to use Editor, Calculator and Processes: what each does, its keys, what it keeps and where, its limits and the messages it shows.

## Parts

- [The Editor](apps-editor.md)
- [The Calculator](apps-calculator.md)
- [Processes](apps-processes.md)

## The three apps

Each is a [capsule](../overview/glossary-boot-root-record.md#capsule) that opens when its label, `editor`, `calculator` or `processes`, is typed in a Terminal ([`userland/capsule_terminal/src/command/builtin/nox/open_name.rs:32-36`](../../userland/capsule_terminal/src/command/builtin/nox/open_name.rs#L32-L36 "named")). All three are in `microkernel-desktop-offline`, the set every desktop [build profile](../overview/glossary-boot-root-record.md#build-profile) includes, so the standard, hardened, air-gapped, qemu and dev images all carry them.

| App | Service | Required capabilities | What it keeps |
|---|---|---|---|
| Editor | `app.text_editor` | `0x1859` | The files you save, in memory only |
| Calculator | `app.calculator` | `0x1819` | Nothing |
| Processes | `app.process_manager` | `0x2001819` | Nothing |

The required capabilities make up each app [capability word](../overview/glossary-boot-root-record.md#capability-word). All three hold CoreExec, IPC, Memory, GraphicsDisplayQuery and GraphicsSurfaceCreate. Editor adds FileSystem, which the [file store](../overview/glossary-dma-pool.md#file-store) requires of every caller. Processes adds ProcessControl, which lets it read every field of every row of the process table and end other processes. None of them holds Network. An image built with `capsule-serial-debug` (standard, qemu and dev, not hardened or air-gapped) also grants each app Debug, its optional capability `0x100`, so it can write log lines to the serial console.

First-boot setup can turn Editor and Calculator off. Processes has no switch. Asking for an app that setup turned off shows a notice ending `turned off at setup`. The other apps are on [The desktop](desktop.md).

## Image viewer and clock

Image Viewer and Clock are in no image that a build profile makes: no profile turns on `nonos-capsule-image-viewer` or `nonos-capsule-clock`. Their code is in the source tree, and the `apps_proofs` proof crate tests parts of it on the build machine. The image viewer is also built into `microkernel-image-viewer-smoketest`, a test kernel with no desktop that exercises only its rotate, scale and viewport steps.

The desktop still names Image Viewer, so you can meet it:

- `image-viewer` typed in a Terminal, and a click on a picture on the desk (`.png`, `.jpg`, `.jpeg`, `.bmp`, `.gif`) asks for it. The kernel has no window it can open for `app.image_viewer` and answers ENOENT, so the notice reads `Image Viewer is not running; it has one window`. If setup turned the Media apps off, it reads `Image Viewer turned off at setup` instead.
- Files hands a picture to the desktop for Image Viewer, and when that fails it opens the picture in its own preview pane and says `that app could not be started; showing a preview`. The pane shows the bytes of a picture as a hexdump, as it does for any file with a zero byte, or more than 30% unprintable bytes, in its first 1024 bytes.

Clock has no tile; its name, `clock`, is one the Terminal knows and asks the desktop to open ([`table.rs:47`](../../userland/capsule_desktop_shell/src/state/apps/table.rs#L47 "Clock")). The date and time on the menu bar are drawn by the desktop shell itself.

## Where this comes from

- The four apps: the app set `microkernel-desktop-offline` in `Cargo.toml`, and the profiles in `tools/nix/config.nix`. Capability words: `CAPSULE_REQUIRED_CAPS` and `CAPSULE_OPTIONAL_CAPS` in each app `Capsule.mk`. Debug on serial builds: `serial_debug_cap` in `src/capabilities/serial_debug.rs`. FileSystem asked of every caller: `userland/capsule_vfs/src/server/fs_gate.rs`. ProcessControl sees every field: `sees_all` in `src/syscall/microkernel/procstat_redact.rs`. Setup switches: `OPTIONAL` in `userland/policy_proto/src/apps/table.rs`.
- Editor: code view and colours, `mode_for_path` in `userland/capsule_text_editor/src/editor/mode.rs`. Last 8 files: `MRU_CAP` in `userland/capsule_text_editor/src/editor/home/mru.rs`. An open file comes to the front: `open_path` at [`userland/capsule_text_editor/src/editor/ws_open.rs:32-36`](../../userland/capsule_text_editor/src/editor/ws_open.rs#L32-L36 "open_path"). Language names: `language_name` in `userland/capsule_text_editor/src/editor/language.rs`. One shared lexer: `classify` in `userland/capsule_text_editor/src/editor/highlight/lex.rs`.
- Editor keys: the checked list, `SHORTCUTS` in `userland/capsule_text_editor/src/editor/info_text.rs`. What `Esc` does: `dismiss` in `userland/capsule_text_editor/src/editor/dismiss.rs`.
- Saving and exporting: Save writes the text alone, `write_to` at [`userland/capsule_text_editor/src/editor/ctrl_save.rs:44-67`](../../userland/capsule_text_editor/src/editor/ctrl_save.rs#L44-L67 "write_to"). Export endings: `render` at [`userland/capsule_text_editor/src/editor/ctrl_export.rs:44-55`](../../userland/capsule_text_editor/src/editor/ctrl_export.rs#L44-L55 "render"). What Export writes: `ABOUT` in `userland/capsule_text_editor/src/editor/info_text.rs`. Editor makes no `persist` call anywhere in `userland/capsule_text_editor/src`. Only the creator may keep a file: `persistable` in `userland/capsule_vfs/src/store/fdtable/persist.rs`.
- Closing and deleting: close prompts, `request_close` and `confirm_quit` in `userland/capsule_text_editor/src/editor/ws_close.rs`. Delete without asking: `apply_menu_action` in `userland/capsule_text_editor/src/editor/ws_menu.rs`.
- Editor limits: 256 KiB, `CAPACITY` at [`userland/capsule_text_editor/src/editor/state.rs:19`](../../userland/capsule_text_editor/src/editor/state.rs#L19 "CAPACITY"). Open refusals: `refuse_open` at [`userland/capsule_text_editor/src/editor/open_limit.rs:34-42`](../../userland/capsule_text_editor/src/editor/open_limit.rs#L34-L42 "refuse_open"). Typing at the limit: `splice` at [`userland/capsule_text_editor/src/editor/edit.rs:92-97`](../../userland/capsule_text_editor/src/editor/edit.rs#L92-L97 "splice"). Paste: `ctrl_paste` at [`userland/capsule_text_editor/src/editor/ctrl_paste.rs:22-24`](../../userland/capsule_text_editor/src/editor/ctrl_paste.rs#L22-L24 "ctrl_paste"). Copy with no selection: `ctrl_copy` in `userland/capsule_text_editor/src/editor/ctrl_copy.rs`. Clipboard cap: `MAX_ENTRY_BYTES` in `userland/capsule_clipboard/src/server/handlers/copy.rs`. Undo depth: `MAX_UNDO` at [`userland/capsule_text_editor/src/editor/undo_push.rs:24`](../../userland/capsule_text_editor/src/editor/undo_push.rs#L24 "MAX_UNDO").
- Editor messages: one reason for any failure to open at a path, `write_file` at [`userland/app_skeleton/src/clients/vfs/write_file.rs:27-41`](../../userland/app_skeleton/src/clients/vfs/write_file.rs#L27-L41 "write_file"). Save and export messages: `save_failed` and `export_failed` in `userland/capsule_text_editor/src/editor/save_said.rs`.
- Calculator: modes, `MODES` in `userland/capsule_calculator/src/calc/mode.rs`. Fixed point: `FRAC` at [`userland/capsule_calculator/src/calc/fixed.rs:19-20`](../../userland/capsule_calculator/src/calc/fixed.rs#L19-L20 "FRAC"). Digits after the point, where the shift is one place too many: `decimal_digits_typed` at [`userland/capsule_calculator/src/calc/actions/digit.rs:50-61`](../../userland/capsule_calculator/src/calc/actions/digit.rs#L50-L61 "decimal_digits_typed"). Scientific functions: `apply` in `userland/capsule_calculator/src/calc/sci/apply.rs`. Factorial: `factorial` in `userland/capsule_calculator/src/calc/sci/factorial.rs`. Programmer word: `BITS` in `userland/capsule_calculator/src/calc/prog/mask.rs`. Unit groups: `CATEGORIES` in `userland/capsule_calculator/src/calc/convert/units.rs`. History: `CAP` at [`userland/capsule_calculator/src/calc/history/ring.rs:20`](../../userland/capsule_calculator/src/calc/history/ring.rs#L20 "CAP").
- Calculator keys: letter case, `classify` at [`userland/capsule_calculator/src/calc/event/key_classifier.rs:32-65`](../../userland/capsule_calculator/src/calc/event/key_classifier.rs#L32-L65 "classify").
- Calculator errors and limits: the three errors, `error_text` at [`userland/capsule_calculator/src/calc/format/error_text.rs:23-30`](../../userland/capsule_calculator/src/calc/format/error_text.rs#L23-L30 "error_text"). Paste as keys: `keys_for` in `userland/capsule_calculator/src/calc/paste.rs`.
- Processes: `Ctrl+Alt+Esc` from any window, `bring_process_manager` in `userland/capsule_desktop_shell/src/server/handlers/escape_chord.rs`. Once a second: `on_tick` keeps the default `tick_interval_ms` of the app skeleton of 1000 ms, [`userland/capsule_process_manager/src/pm/app.rs:47-55`](../../userland/capsule_process_manager/src/pm/app.rs#L47-L55 "on_tick") and [`userland/app_skeleton/src/app/behavior.rs:31-33`](../../userland/app_skeleton/src/app/behavior.rs#L31-L33 "tick_interval_ms"). Screens: `SCREENS` in `userland/capsule_process_manager/src/pm/state/screen.rs`.
- Processes keys: the key table in `userland/capsule_process_manager/src/pm/ui/keys_table.rs`.
- Ending a process: two presses, `end_selected` at [`userland/capsule_process_manager/src/pm/state/kill.rs:39-58`](../../userland/capsule_process_manager/src/pm/state/kill.rs#L39-L58 "end_selected"). End Process sends `MkKill` with `SIGTERM`: [`userland/capsule_process_manager/src/pm/state/types.rs:36-39`](../../userland/capsule_process_manager/src/pm/state/types.rs#L36-L39 "SIGTERM"). Who may end what: `sys_kill` at [`src/syscall/microkernel/kill.rs:30-66`](../../src/syscall/microkernel/kill.rs#L30-L66 "sys_kill"). The kernel answer: `kill_note` at [`userland/capsule_process_manager/src/pm/state/notes.rs:69-76`](../../userland/capsule_process_manager/src/pm/state/notes.rs#L69-L76 "kill_note"). Protected processes: `CRITICAL` at [`userland/capsule_process_manager/src/pm/critical.rs:21-34`](../../userland/capsule_process_manager/src/pm/critical.rs#L21-L34 "CRITICAL").
- What the status strip says: findings, `evaluate` in `userland/capsule_process_manager/src/pm/security/monitor.rs`. Watched services: `SERVICES` in `userland/capsule_process_manager/src/pm/security/watchlist.rs`. Empty table: `empty_table` in `userland/capsule_process_manager/src/pm/state/notes.rs`. Process limit: `MAX_PROCS` in `userland/capsule_process_manager/src/pm/state/types.rs`. Readings kept: `SAMPLES` in `userland/capsule_process_manager/src/pm/state/samples.rs`.
- Image Viewer and Clock: no profile turns them on, `Cargo.toml` and `tools/nix/config.nix`. Code: `userland/capsule_image_viewer` and `userland/capsule_clock`. No window for `app.image_viewer`: `PendingApp::named` at [`src/userspace/init/instance_spawn/named.rs:23-41`](../../src/userspace/init/instance_spawn/named.rs#L23-L41 "named"). The notice: `not_opened` at [`userland/capsule_desktop_shell/src/state/says/launch.rs:45-50`](../../userland/capsule_desktop_shell/src/state/says/launch.rs#L45-L50 "not_opened"). Preview fallback: `open_selected` in `userland/capsule_file_manager/src/fm/event_open.rs`. Hexdump test: `is_binary` in `userland/capsule_file_manager/src/fm/preview_is_binary.rs`. Menu bar clock: `userland/capsule_desktop_shell/src/render/topbar/status.rs`.

## See also

- [The desktop](desktop.md)
- [Files](files.md)
- [Terminal](terminal.md)
- [Settings](settings.md)
- [Boot modes](../install/boot-modes.md)
- [Profiles](../build/profiles.md)
- [Userland](../userland/README.md)
- [Capsule isolation](../security/capsule-isolation.md)
