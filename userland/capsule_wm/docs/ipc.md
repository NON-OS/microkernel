# capsule_wm: IPC, stacking and focus

What the window manager needs from the kernel, the messages it serves, and how windows stack and take focus.

## Microkernel contract

The manifest grants `IPC` and `Memory`, and no `Debug`:

```text
CAPSULE_REQUIRED_CAPS = 0x18
```

No driver, IRQ, or DMA authority. Every interaction with peer capsules
rides `mk_ipc_call` and `mk_ipc_send_to_pid` over the standard `NWMP`
envelope.

## IPC surface

Service endpoint: `service:4330:wm`. Reply endpoint: `reply:4331:endpoint.wm.reply`.

| op                     | code | body                                              |
| ---------------------- | ---: | ------------------------------------------------- |
| `OP_HEALTHCHECK`       | 0x01 | empty                                             |
| `OP_WINDOW_OPEN`       | 0x02 | `window_id u32, kind u32, x u32, y u32, w u32, h u32` |
| `OP_WINDOW_CLOSE`      | 0x03 | `window_id u32, _pad u32`                          |
| `OP_WINDOW_MOVE`       | 0x04 | `window_id u32, _pad u32, x u32, y u32`             |
| `OP_WINDOW_RESIZE`     | 0x05 | `window_id u32, _pad u32, w u32, h u32`             |
| `OP_WINDOW_FOCUS`      | 0x06 | `window_id u32, _pad u32`                          |
| `OP_WINDOW_RAISE`      | 0x07 | `window_id u32, _pad u32`                          |
| `OP_LIFECYCLE_SUBSCRIBE` | 0x08 | empty                                           |
| `OP_WINDOW_MINIMIZE`   | 0x09 | `window_id u32, _pad u32`                          |
| `OP_WINDOW_RESTORE`    | 0x0A | `window_id u32, _pad u32`                          |
| `OP_QUERY_TOPMOST`     | 0x0B | `x u32, y u32`; replies with the project, window and window-local point |
| `OP_ROUTE_FOCUS`       | 0x0C | `owner_pid u32, window_id u32`; the input router only |
| `OP_QUERY_FOCUS`       | 0x0D | empty; replies with the focused owner and window   |
| `OP_WINDOW_MAXIMIZE`   | 0x0E | `window_id u32, flags u32, x u32, y u32, w u32, h u32` |
| `OP_BOTTOM_BAND_SET`  | 0x11 | `logical u32`; the desktop shell only (by the pid the kernel stamps), else `E_PERM`: the band at the foot of the screen, at scale 1, that new windows keep clear of; 0 clears it, past 240 is `E_INVAL` |
| `OP_BOTTOM_BAND`      | 0x12 | empty; replies with the band at scale 1 (`u32`), 0 when none is kept or the shell that set it is gone |

Every window op acts on the windows of the sender. A frame whose header
`parse` refuses is still answered, with `E_BAD_MAGIC`, `E_BAD_VERSION` or
`E_BAD_LEN` and the op and request id it named ([`src/protocol/decode.rs`](../src/protocol/decode.rs)).

`window_id` is per-pid; the wm keys the table by `(owner_pid, window_id)`.
One pid holds at most `PER_OWNER` windows, half the table, so no client can refuse every
other program a window; past it `OP_WINDOW_OPEN` answers `E_NOMEM` as for a full table
([`src/window/table/insert.rs`](../src/window/table/insert.rs), held by `userland/wm_proofs`). The windows and lifecycle
subscriptions of a pid that ended are dropped by the serve loop sweep
([`src/server/runner/sweep_dead.rs`](../src/server/runner/sweep_dead.rs)).

## Stacking and focus

Every raise goes through `z_order::raise`, which takes a new top `z` only
when another window sits above, and the raise, restore, maximize and open
handlers send the compositor `OP_FOCUS_SET` exactly when the order moved.
The compositor stacks layers in the order it hears of raises, so the window
drawn on top is the one `topmost_hit_at` gives the next click to.
`OP_ROUTE_FOCUS`, sent by the input router on a press, goes through
`focus::press_focus`: the window is raised and focused in one step before
the press is delivered. Tooltips take no focus. The rules are held by
`userland/wm_proofs` (`press_tests.rs`) and, end to end with the
compositor and the router, by `userland/desktop_proofs`.

The page is [Applications, window manager and desktop shell](../../../docs/userland/writing-an-app.md).
