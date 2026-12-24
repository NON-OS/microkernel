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
| `glob` | Pathname expansion of unquoted `*`, `?` and `[...]` words over a caller-supplied directory lister, bounded in entries and names. `glob::glob_line(line, list)`; the terminal lists the vfs for it and a session lists what `Host::list_dir` answers (nothing on a host with no filesystem, so a pattern stays as typed). |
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
| `session` | The headless session: `Session::run_line(line, out, host)`, with `if`/`for`/`while`, wildcards in a command or a `for` list, the shared builtins, the pipe filters, the variables of the session and aliases (`alias`, `unalias`, each held to 1024 bytes and 64 a session), `type`/`which`, `history` (the last 64 lines, 4096 bytes of each), `clear`, `version` (the release, from VERSION), `attest` and `pcr` (the measured-boot state the kernel recorded, as the terminal prints it), `help` and `commands` (every command by group with what it does), `help NAME` and `man NAME` (its page: how it is written, what it does, lines to try; `session/pages.rs` holds one page for exactly each name the session runs, and the completion menu shows each page summary), and `whoami`, which prints the login nsh.front admitted the session as (user, role, key digest). |
| `util` | Two pure leaf helpers (`is_space`, `format_u64`). |
| `edit` | The line editor every NØNOS shell types into: terminal bytes in, a drawn prompt and finished lines out. See [the line editor](docs/edit.md). |
| `term` | A shell behind a terminal: the editor and the session together, driven by terminal bytes, window sizes and time, answering with the commands to record, the bytes to send and the exit. nsh.front runs one per connection. |

Everything here is a byte-for-byte move of the capsule former
`command::{parse, flags, suggest}` and `command::dispatch::{expand,
alias_expand, statements, redirect, tool_admit, filter, route}`; the only edits
were re-homing two leaf helpers (`crate::util`) and the flag module path
(`crate::flags`), and widening four `pub(crate)`/`pub(super)` items to `pub` so
the capsule can reach them across the crate boundary (`route::find::{Shell,
route}`, the four group enums, `filter::apply`).

## Parts

- [The line editor and its catalog](docs/edit.md)
- [Untrusted input, and the proofs and fuzzing of the editor](docs/edit_safety.md)
- [The output coupling, the headless contract and the capability surface](docs/contract.md)

## Proof coverage

- `nonos_shell_proofs`: the shared builtins, moved and new, through a
  recording sink and a scripted host (including RFC 8032 test 1 for
  `ed25519`), and the session: gating, each control-flow form, both bounds,
  pipes, every syntax refusal, `exit`, names, aliases and wildcards.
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
