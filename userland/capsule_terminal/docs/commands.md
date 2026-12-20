# capsule_terminal: commands, tool tiles and the network route

This page covers the commands the terminal runs, the tool tiles of the
Launchpad, and the network route its commands take.

## Commands

`exec` and the `nox` table hold the builtins: files (`ls`, `cat`, `cp`, `mv`,
`rm`, `find`, `tree`, `grep` and the rest, over vfs under the pid of the terminal), shell (`echo`, `set`, `alias`, `history`, `theme`, `help`), jobs and
processes (`jobs`, `fg`, `bg`, `kill`, `ps`, `exec`, `run`), system (`about`,
`uptime`, `capsules`, `receipt`, `bench`), network (`ping`, `ifconfig`,
`nslookup`, `nym`, `http`/`curl`/`get`/`fetch`, `pull`, `push`, `git`) and
apps (`market`, `apps`, `install`, `pkg`, `qwen`). Statements chain with `;`,
`&&`, `||` and `&`; `<`, `>`, `>>` and pipes work, and ten builtins
(`grep`, `sort`, `uniq`, `cut`, `nl`, `wc`, `head`, `tail`, `tac`, `rev`) act
as filters over the lines of a pipeline, taking the same flags as on their own;
`sort`, `uniq`, `cut`, `nl`, `tac` and `rev` also read the files named after
them. Only these read a pipe: another command after a `|` stops the pipeline
and says so. `help <command>` has a page for every command `help` lists, and
`terminal_line_proofs` holds the two lists together.

## Launchpad tool tiles

A tool tile in the Launchpad, which only a `desktop-dock` build has and no image turns on
(`userland/capsule_desktop_shell/Capsule.mk:33-40`), hands the Terminal a command line through the
shell `OP_TAKE_OPEN_ARG`, the call the editor uses to take a path
(`term/handed/`). The reply is `run:<line>` (run it as typed) or
`type:<line>` (leave it on the prompt, cursor at the end, for its
arguments). No path starts with either word, and anything else is ignored,
as is a line with a control byte in it. The window asks on every tick for
its first 3 s, so a command from the tile that launched it shows up with the
window. After that it asks twice a second, which covers a tile clicked while the Terminal is open and raised. The command goes into the untouched
tab of a fresh window, or a new tab otherwise. A run goes through `on_enter`
like a typed line, so it is echoed, kept in history and its output lands in
that tab. Only the shell can answer the call (`desktop_shell` is a name no
other capsule may register), and the shell answers a command only to a
Terminal window and only one a Launchpad tile left.

## Network route

`http` and its aliases, and `git`, connect through `nonos_route_link`
`Route::chosen`: Nym through `net.socks5`, Tor through `net.anon`, a direct
socket only when Direct is the default network of the system, and no connection
with the reason when the chosen network is not running. `ping` and `nslookup`
cannot cross an anonymity network and refuse unless Direct is chosen. `pull`
goes directly on Direct and through `net.anon` on any other default, as an
the download of install does (`userland/capsule_terminal/src/command/builtin/nox/pull/route.rs`); with `net.anon` not running it
refuses and never falls back to Direct.
`push` resolves through `net.dns` and connects over `net.tcp` directly, and so
runs only when Direct is chosen.
