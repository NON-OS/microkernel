# desktop_proofs

Host-runnable proofs for the pointer path end of the desktop to end. One press
on the title bar of a window is driven through the real input router press
grab (`capsule_input_router/src/state/press.rs`), the window manager
stack, focus and hit test (`capsule_wm/src/`), the scene of the compositor and
raise (`compositor/src/state/`), and the chrome of app_skeleton, dispatch,
drag and press grab (`app_skeleton/src/runner/`), each included through
`#[path]` under the module paths its files name each other by. `src/runner/desk/`
is the small desktop that wires them together. The mounts sit in six
folders by owner (`from_wm`, `pointer_path`, `shell_desk`, `shell_dock`,
`shell_actions`, `shell_frames`), re-exported at the crate root; the proofs
are under `src/tests/`, and those that reach app_skeleton runner pieces
under `src/runner/tests/`.

| Tests | What they hold |
|---|---|
| `one_press_tests` | one press on the title bar of a covered window raises it, focuses it and starts its drag; after every step the window drawn on top is the one a press there would hit |
| `drag_tests` | the drag state machine, the press routing inside a window and the press grab of the router, each driven directly |
| `frame_scale_tests` | the frame of a window at the display scale of the shell: title bar, buttons, border and title grow by the rounding of the shell, each button answers where it is painted, the drag still tells the bar from the border, and a window grows by the frame so its content keeps its size |
| `title_bars` (its own binary) | every window title the programs' manifests give, read from the tree with the width of the window it heads, fits the room its title bar leaves before the controls at every Text size and at 4, 5, 6 and 8 quarters, so none is cut with `…`; and each title bar drawn, focused and not, at the usual Text size and the largest, in the first theme and in high contrast, on the 1024x768 scale in the window the runner opens there and at 5, 6 and 8 quarters, with the toolkit watching its text, cuts nothing (`tests/title_bars.rs`) |
| `name_spelling` (its own binary) | every string literal in the desktop's programs that says the system's name says "NØNOS" in UTF-8 as written: no NONOS, NoNOS, N0NOS or Nonos, no escaped or Latin-1 Ø, no name cut to "N…"; a name joined to a code identifier, and a serial line opening with a `[TAG]`, stand; one form left for its owner is named and fails once put right (`tests/name_spelling.rs`) |
| `icon_kept` (its own binary) | every icon of the shared set, at 12 to 48 pixels under an opaque and a half tint, blends to the same pixels drawn the first time, drawn again from what the toolkit kept, and drawn from its mask directly; what is kept stays inside its budget (`tests/icon_kept.rs`) |
| `windows_return` (its own binary) | an app window open when a display is pulled out, at every place a person can drag one on a 3840x1080, 1920x2160 or 3840x2160 canvas and at the sizes apps open at, is wholly on the 1920x1080, 1366x768, 1280x720 or 1024x768 canvas left, clear of the menubar and the dock's band, shrunk only when the work area cannot hold it and never below the runner's floor while it can; a window already on screen stays, a full-screen one takes the new full-screen rect, the canvas is asked every two seconds, and both runner loops follow it; a window on the dock is brought back the same way when it is shown again, and a move leaves the focus where it was (app_skeleton `runner/canvas_rule.rs`, `runner/bring_back.rs`, `tests/windows_return.rs`). Eleven host mutants each fail it (verification/host_mutants/app-canvas-follow.json) |
| `delivery_tests` | app_skeleton `parse_delivery` takes any frame without a panic and yields an event only from a whole NINP frame with a known kind |
| `tray_share_tests` | the tray of the desktop shell holds each client to half and removes the items of clients that ended (`capsule_desktop_shell/src/state/tray/`) |
| `toast_spoken_tests` | each toast as a screen reader hears it, on the held log as it goes up: `[TOAST]`, its level, its words as the panel shows them, then how many others are up; a repeat still up is not said again, and a state put up in place of another is said as its new value (`capsule_desktop_shell/src/state/toast/spoken.rs`) |
| `close_line_tests` | the `[WIN-CLOSE]` line the shell says on the serial when a window closes, by its own button or the end of its app (`capsule_desktop_shell/src/server/close_line.rs`): the label, pid and window, and always one line |

Run: `cargo test` in this directory. The desktop is described in
[Applications, window manager and desktop shell](../../docs/userland/writing-an-app.md)
and [Compositor](../../docs/using/desktop.md).
