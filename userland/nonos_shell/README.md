# nonos_shell

The command of the NØNOS terminal **language**, carved out of `capsule_terminal`
into a host-agnostic library so a headless `nsh` session and the local GUI
terminal run the **same** parser, the same statement/redirect grammar, the same
route tables and the same pipe filters. `no_std` + `alloc`, no GUI, no
scrollback, no syscalls.

The first wave moved the portable language core. The second moved the
builtins that need nothing of the terminal, added a `Host` trait for what a
builtin asks of the machine, added the builtins an nsh session needs, and
added a headless session with control flow, which nsh.front now runs. The
builtins tied to the terminal `State` and the GUI stay in
`capsule_terminal`, which consumes this crate. See "What remains" below.

## Public modules

| Module | What it is |
|---|---|
| `parse` | Tokenize a line into words, quote-aware. `parse::parse`, `parse::Argv`. |
| `flags` | Short/long flag tables (`-n`, clustered, `--`). `flags::{parse, parse_usize, Spec, Parsed}`. |
| `expand` | `$NAME` / `$?` substitution over a caller-supplied var set + status. `expand::expand(line, vars, last_status)`. |
| `alias_expand` | Alias substitution over a caller-supplied alias set. `alias_expand::alias_expand(stmt, aliases)`. |
| `statements` | Split a line on `;`, `&&`, `||`, `&`, quote-aware. `statements::{split_program, Conn, Stmt}`. |
| `redirect` | The redirect plan (`<`, `>`, `>>`, `2>&1`). `redirect::{plan, is_operator, Sink, Source, Plan}`. |
| `tool_admit` | Whether a tool is admitted given its redirect plan. `tool_admit::{admit, hears_end_of_input}`. |
| `suggest` | "did you mean" nearest-command. `suggest::{nearest_two, distance}`. |
| `filter` | Pipe filters: `grep sort uniq cut nl wc head tail tac rev`, over a pipe, a redirected file, or named files. `filter::{apply, count, input, text}`. |
| `route` | Which command each name means: the four group tables (`Info`, `Session`, `Files`, `Net`) + the cross-table lookup. `route::find::{route, Shell}`. |
| `out` | `ShellOut`: the output sink a caller plugs in. |
| `host` | `Host`: what a builtin asks of the machine (randomness, wall clock, uptime, memory, the process table, the measurement of the boot, reading a file). Every answer may be refused. |
| `builtin` | The shared builtins: `echo printf seq hex b64 hash rand` (moved from the terminal, byte for byte in behaviour), and `basename dirname diff date uptime mem ps ed25519 test` (new). |
| `session` | The headless session: `Session::run_line(line, out, host)`, with `if`/`for`/`while`, the shared builtins, the pipe filters, the variables of the session and aliases (`alias`, `unalias`, each held to 1024 bytes and 64 a session), `type`/`which`, `history` (the last 64 lines, 4096 bytes of each), `clear`, `version` (the release, from VERSION), `attest` and `pcr` (the measured-boot state the kernel recorded, as the terminal prints it), `help` and `commands` (every command by group with what it does), `help NAME` and `man NAME` (its page: how it is written, what it does, lines to try; `session/pages.rs` holds one page for exactly each name the session runs, and the completion menu shows each page summary), and `whoami`, which prints the login nsh.front admitted the session as (user, role, key digest). |
| `util` | Two pure leaf helpers (`is_space`, `format_u64`). |
| `edit` | The line editor every NØNOS shell types into: terminal bytes in, a drawn prompt and finished lines out. See "The line editor" below. |
| `term` | A shell behind a terminal: the editor and the session together, driven by terminal bytes, window sizes and time, answering with the commands to record, the bytes to send and the exit. nsh.front runs one per connection. |

Everything here is a byte-for-byte move of the capsule former
`command::{parse, flags, suggest}` and `command::dispatch::{expand,
alias_expand, statements, redirect, tool_admit, filter, route}`; the only edits
were re-homing two leaf helpers (`crate::util`) and the flag module path
(`crate::flags`), and widening four `pub(crate)`/`pub(super)` items to `pub` so
the capsule can reach them across the crate boundary (`route::find::{Shell,
route}`, the four group enums, `filter::apply`).

## The line editor: `edit`

One editor for the remote nsh session and the local terminal alike. It reads
the bytes a terminal sends and writes the bytes a terminal draws, so it runs
the same over a sealed nsh session as in the grid of a terminal emulator. A host
keeps one `edit::Editor` for as long as its shell lives:

```rust
let mut ed = Editor::new(Caps { utf8: true, colour: Colour::Rgb, cols, rows });
ed.probe_encoding(now, &mut out);           // asks the terminal: UTF-8 or ASCII
// on Event::Probed: ed.set_prompt(prompt); ed.read_line(&cat, &mut out)
for e in ed.feed(&bytes, now, &cat, &mut out) {
    match e {
        Event::Line(line) => { /* run it, then read_line again */ }
        Event::Interrupt | Event::Suspend | Event::EndOfInput => { /* for the running program */ }
        Event::Eof => { /* end */ }
        Event::Probed { .. } => {}
    }
}
ed.tick(now, &cat, &mut out);               // a lone Escape, an unanswered probe
ed.resize(cols, rows, &cat, &mut out);
ed.print_above(job_output, &cat, &mut out); // the line is drawn again below it
ed.detach(); ed.attach(cols, rows, &cat, &mut out);
```

What it gives the person typing:

- a two-line prompt: user and host, the directory (its start given up when
  the row is too narrow), the attestation of the machine when the host knows it,
  the jobs running, and the last exit status when it failed; `╰─Ø` to type
  after, `╰─#` for root; ASCII (`.-`, `'-$`) on a terminal without UTF-8;
- Emacs-style editing: character, word and line moves, cut to either end and
  by word with cuts joined, put back and cycle (`Ctrl-Y`, `Alt-Y`), the last
  word of the previous command (`Alt-.`), swap, case, undo and redo a word at
  a time, `Ctrl-V` for a literal key; the full table is in `edit/keys.rs`;
- commands over several lines: Enter runs a command only when it is whole
  (quotes closed, no trailing `\`, `|`, `&&` or `||`, every block closed) and
  starts another line otherwise; `Alt-Enter` always starts one. The lines are
  joined into the one line the session reads (`edit/join.rs`);
- bracketed paste: pasted text goes in as text, line ends included, and runs
  only on Enter;
- colours as the line is typed, from the shell reading of it
  (`edit/lex.rs`): known and unknown commands, a filter that only works after
  `|`, keywords, flags, quoted text, `$NAME`, operators, redirects, and paths
  the host says exist; brand tokens on 16, 256 and 24-bit colour terminals,
  bold and underline only on a terminal without colour;
- a suggestion after the cursor from the newest matching history entry,
  taken whole with Right or End, a word at a time with Alt-F;
- Up and Down move between the lines of a command, then walk the history
  entries that start with what was typed;
- Tab completion of commands, arguments, paths and `$NAME`, best matches
  first (exact start, then any case, then anywhere in the name), quoted when
  a name needs it; a shared start goes in, then a menu with descriptions or
  a grid, walked with Tab, Shift-Tab and the arrows, scrolled with a line
  saying where;
- Ctrl-R search through the history, Ctrl-S back, with the match marked;
- `read_secret` for a passphrase: nothing shown, kept, cut, undone,
  suggested or completed, and nothing left once it is read or given up;
- resizing, output above the line, detaching and attaching without losing
  the line, its undo steps, a search or a menu;
- any terminal size the client reports, down to one column or one row:
  a glyph wider than the whole row is drawn as a one-cell `?`, and nothing
  is drawn further below the cursor than the screen holds (the rest of the
  line, a suggestion, the search line, the menu), so the editor always knows
  where the cursor stands and can bring it back to the line;
- UTF-8 with wide characters and combining marks (widths from the Unicode
  Character Database, in `edit/width_table.rs`, written by
  `tools/nonos-unicode-width/gen.py`; `gen.py --check` fails when the table
  is not what the Unicode of the running Python gives), or ASCII, decided by
  asking the terminal (`probe_encoding`: one column for `Ø` means UTF-8; no
  answer in 750 ms means ASCII).

### Every name from one place: `edit::Catalog`

Completion, the menu, the colour of a command word and "is this a command"
all read one `Catalog`: the commands with their kind (keyword, builtin,
filter, alias, tool, app, installed app), what a command takes, the entries
of a directory, whether a path exists, the variables. The catalog of a host holds
what it can reach. `edit::SessionCatalog` is that of the headless session: its
names, filters, keywords, aliases and variables, and no files or apps, since
it holds neither. The catalog of the terminal adds its files and the desktop
launchable apps, and the game wraps of the terminal either to hide commands not
yet earned.

### Untrusted input and what reaches the terminal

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

### Proofs and fuzzing

`nonos_shell_proofs` drives the editor against a terminal model
(`userland/nonos_shell_proofs/src/screen.rs`) that reads exactly the escapes the editor writes and
records anything else; every proof expects nothing else. `edit_decode.rs`,
`edit_line.rs`, `edit_screen.rs` and `edit_complete.rs` hold the proofs;
`fuzz/` holds `edit_decode`, `edit_keys`, `edit_paste` and `edit_line`, all
run in CI. `cargo run --bin shell_on_host` runs the editor and a session in
the terminal it is started from, for seeing and recording it on a
development machine.

## The output coupling: `out::ShellOut`

The one environment coupling the language exposes is **where output lines go**:

```rust
pub trait ShellOut {
    fn writeln(&mut self, line: &[u8]); // one line; the sink adds its own terminator
}
```

- The GUI terminal implements it over its scrollback `Output`
  (`capsule_terminal/src/command/output/shell_out.rs`): `writeln` pushes a line
  into the scrollback ring, exactly as `Output::writeln` always did.
- A headless `nsh` session implements it over its session byte stream.
- `out::Sink` is a no-op sink (status without text, and for tests).

This mirrors the capsule existing `Output::writeln(&[u8])` one-to-one, so a
builtin migrated from `&mut Output` to `&mut dyn ShellOut` prints the same bytes
in the same order. The shared builtins take `&mut dyn ShellOut`; the terminal
passes its `Output`, an nsh session passes `out::Crlf`, which ends each line
with `\r\n` for the terminal at the other end.

A line can also be written in parts, each with a tone (`out::Tone`: heading,
name, good, bad, quiet): `ShellOut::styled`. A sink that shows no colour
(a pipe, the scrollback, a proof) gets the parts joined, the same line
`writeln` would have had. The shell behind a terminal (`term`) makes each
part safe (`term::visible`) and then colours it for the terminal at hand, so
the colour is the only escape command output can carry. `help`, `ps`,
`attest`, `whoami` and "command not found" use it.

## Headless consumption contract (what nsh adopts)

A headless caller keeps one `session::Session` per connection and hands it
each typed line with an output sink and a `Host`:

```rust
let mut out = nonos_shell::out::Crlf::default();
match session.run_line(line, &mut out, &mut host) {
    Flow::Next => send(&out.0),
    Flow::Exit(code) => end(code),
}
```

A host that has a terminal rather than lines runs `term::TermShell`, which
puts the line editor in front of the session and hands back, in order, the
commands to record, the bytes to send and the exit (nsh.front does this).

`run_line` splits the line into statements (`;`, `&&`, `||`), reads them into
control flow (`if`/`then`/`else`/`fi`, `for NAME in WORDS; do ...; done`,
`while ...; do ...; done`, nested to 16 deep), and runs each simple command
when it is reached: aliases, then `$NAME`/`$?`, then words, then one builtin,
or a builtin whose lines pass the filters after each `|`. A `while` stops
after 10 000 rounds and a line after 100 000 commands. Redirects and
background jobs are refused, since a session holds no filesystem and no job
table. the shell of nsh.front (`capsule_nsh_front/src/shell.rs`) is this loop.

The GUI terminal still runs its own spine (`command::dispatch`), which calls
the shared builtins through the same names.

## Capability surface

A shared builtin reaches the machine only through `Host`, and every `Host`
answer may be None or false. A builtin whose host refuses prints why and
fails; it never assumes a grant. The terminal `Host`
(`capsule_terminal/src/command/host.rs`) answers from the capabilities of the terminal. nsh.front (`capsule_nsh_front/src/shell_host.rs`) answers
randomness, the clocks, memory and the process table, and refuses files,
since it holds no filesystem capability. The kernel hands a process without
AttestRead or ProcessControl each process pid, parent, state and name with
its counters cleared, which is all `ps` prints.

The builtins still in the terminal reach the kernel through `nonos_libc`
under the terminal manifest (`capsule_terminal/Capsule.mk`): FileSystem
(`ls cat cp mv rm mkdir ... cd`), Network (`ping`, `nslookup`,
`nox http/pull/push`, `nym`), AppInstall (`market`), SpawnWindow (`nox install`,
`tool`) and AttestRead (`attest`, `receipt`).

## Proof coverage

- `nonos_shell_proofs`: the shared builtins, moved and new, through a
  recording sink and a scripted host (including RFC 8032 test 1 for
  `ed25519`), and the session: gating, each control-flow form, both bounds,
  pipes, every syntax refusal, `exit`, names and aliases.
- `nsh_server_proofs` `session_shell`: the real client logged in to the real
  server, lines run through the session as nsh.front wires it, the client
  output and the record checked.
- `terminal_line_proofs` (369) and `terminal_host_proofs` mount this crate
  files by `#[path]` and still pass. The `line-proofs` feature exposes
  `route::find::names` for the route-table proofs.

## What remains for full extraction

- **The builtins tied to `State`.** `fs`, `ping`/`nslookup`, `ps`, `nox`,
  `market`, `qwen`, `bench`, `git`, `jobs` and the info builtins still take
  the terminal `State` or reach `nonos_libc` directly. Each needs the `Host`
  methods its capability implies (directory listing, stat, sockets) before it
  can move. An nsh session would also need the capability itself: nsh.front
  holds none of FileSystem, AppInstall or SpawnWindow, and adding one changes
  its measured capability mask.
- **The editor in its hosts.** nsh.front runs it (`term::TermShell`). The GUI
  the line editor of the terminal (`event/` and `term/line`) moves to this one,
  and the console of the game hosts it in a `nonos_vt` grid.
- **The terminal dispatch spine.** `command::dispatch::{exec, run,
  pipeline, write_redirect}` stays in the terminal: it writes redirects
  through the VFS and runs jobs, which the session refuses. The terminal does
  not run the new builtins or `if`/`for`/`while` yet; routing them there
  needs the route table, completion and help entries, and the line proofs
  that pin them.

## Nix inputs

The path dependencies of this crate (`nonos_hash`, `nonos_base64`,
`nonos_ed25519`) and the new mounts reach `tools/nix/inputs.json`, which is
regenerated by `python3 tools/nix/inputs.py`. That file already differed from
the tree before this wave; the seal writes it again.
