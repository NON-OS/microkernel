# nonos_launch_proto

The wire format of the two launch requests of the desktop shell, which a Terminal
makes to open an app by typing its name. The desktop shell answers them
(`capsule_desktop_shell`, `server/handlers/launch_by_name/`); the shell command
engine asks them. Both ends read the layout from this crate.

| Op | Value | Request body | Reply body (after the status word) |
|---|---|---|---|
| `OP_LAUNCH_LIST` | 0x0014 | empty, or the generation held (u32) | generation (u32, never 0), count (u16), then per entry: kind (u8: 1 app, 2 tool, 3 installed), open (u8: 0 or 1), length (u8), label; or generation and count 0xFFFF ("unchanged") when the generation of the request is the shell |
| `OP_LAUNCH` | 0x0015 | one label, exactly as listed | status (u8: 1 opened, 2 raised, 3 awaiting consent, 4 refused), length (u8), the shell words |

Both are answered only to a Terminal process with a window on the desktop;
anyone else, a headless nsh session included, gets `E_PERM`.

Labels are 1 to 64 printable bytes; a list holds at most 512 entries, so a
list reply is at most `LIST_REPLY_MAX` bytes. Every reader here is strict: a
count that does not match its entries, a length past the end, a kind, flag
or status out of range, a control byte, or a byte left over is refused,
never read short. `cargo test` holds the round trips and each refusal.
