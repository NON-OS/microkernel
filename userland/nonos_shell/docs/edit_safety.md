# nonos_shell: untrusted input, proofs and fuzzing

This page covers what the line editor lets reach the terminal from untrusted
input, and how that is proved and fuzzed.

## Untrusted input and what reaches the terminal

Every byte the terminal sends is input from the other side of the session.
The decoder (`edit/decode.rs`) holds a control sequence to 32 bytes and
swallows the rest of a longer one to its end, holds a paste to 16 KiB,
drops a lone Escape or an unfinished sequence after 50 ms so it cannot
swallow the next keys, drops bytes that are not UTF-8, and reads a cursor
position report only as the answer to a probe the editor sent; any other is
dropped, never typed. The line is held to 8 KiB, the history to 1000 entries
and 256 KiB, the undo steps to 128, the cuts to 16, keys typed while a
command runs to 512, output held while detached to 64 KiB.

The painter (`edit/paint.rs`) is the one place bytes for the terminal are
made from text. A control character, DEL, a C1 control, a bidirectional or
invisible format character, or a combining mark with nothing to sit on is
written escaped (`^[`, `<U+202E>`) in reverse video, never as itself; bytes
that are not UTF-8 are shown as U+FFFD; on an ASCII terminal every
non-ASCII character is a `?`. This holds for the line, the fields of the prompt,
the suggestion, the menu and the search. Output a host passes to
`print_above` is the host and is written as it is.

## Proofs and fuzzing

`nonos_shell_proofs` drives the editor against a terminal model
(`userland/nonos_shell_proofs/src/screen.rs`) that reads exactly the escapes the editor writes and
records anything else; every proof expects nothing else. `edit_decode.rs`,
`edit_line.rs`, `edit_screen.rs` and `edit_complete.rs` hold the proofs;
`fuzz/` holds `edit_decode`, `edit_keys`, `edit_paste` and `edit_line`, all
run in CI. `cargo run --bin shell_on_host` runs the editor and a session in
the terminal it is started from, for seeing and recording it on a
development machine.
