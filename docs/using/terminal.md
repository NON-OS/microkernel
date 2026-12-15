# Terminal

How to use the NONOS shell: the street it opens on, tabs, line editing, pipes and redirects, background jobs, every built-in command, git over HTTPS, and what `Ctrl+C` does.

## What it is

Terminal (`app.terminal`) is one [capsule](../overview/glossary-boot-root-record.md#capsule). The parser, the built-in commands and job control all run inside it; there is no separate shell process. It also starts programs that are not built in, and runs them as foreground or background jobs with the keyboard as their input.

A typed name runs through one of four routes, and `type <name>` says which:

```mermaid
flowchart LR
    line["typed line"] --> qwen["qwen question"]
    line --> tool["installed tool"]
    line --> store["store tool"]
    line --> builtin["built-in command"]
```

- A line that starts with `qwen` is a question for the local model. It is sent to the model as typed, and history keeps only `qwen` and the tier, never the question. See [Local model](local-ai.md).
- An installed tool is a separate signed program, started as `tool.<name>`: `grex`, `dotenv-linter`, `pastel`, `jsonxf`, `tokei`, `huniq`, `csview`, and `linux`. [Command-line tools](command-line-tools.md) covers the first seven, and [Linux programs](linux-programs.md) the last.
- A store tool is one of `sd`, `tokio-smoke` and `std_proof`, loaded from the package store when the store holds it.
- Everything else is a built-in command, listed below.

## The street

The Terminal first opens on a street, not a prompt: a neon city at dusk in pixel art, drawn from the counters of the machine itself, along which a runner goes to the places the machine is used from. The shell is one of those places, the console at the west end. The first time, a walkthrough of three steps shows the way to the signboard and the console; `Esc` skips it, and `F1` shows the keys at any time. After that the Terminal opens on the side it was left on: closed from the shell, it opens at the prompt, and `` Ctrl+` `` steps out to the street.

| Key | On the street |
|---|---|
| `←` `→` or `A` `D` | run along the street; any two walking keys at once go diagonally |
| `E`, or `↑` / `W` at a place | use the place the runner stands at |
| a click on the street | run there; a click on a place runs to it and uses it, and any walking key takes the runner back |
| `` Ctrl+` `` | step into the shell, or back out to the street, from anywhere |
| `F1` | the card of keys |
| `Esc` | close what is open, or skip the walkthrough |

The switch at the left of the title bar, `WORLD` and `CONSOLE`, does what `` Ctrl+` `` does and always says which is in front.

Six places can be used, each opening a real part of the system. An `[E]` with a word over a place says the runner is in reach and what it is for.

| Place | `[E]` | What it opens |
|---|---|---|
| The console | `SHELL` | the shell, in the tab in front; `` Ctrl+` `` comes back out |
| The tall neon sign | `MACHINE` | the machine in numbers: uptime, memory in use, what the file store files hold, capsules, CPU and load, context switches, IPC, network traffic, whether the Nym mixnet and Tor are up, and the busiest capsules |
| The hotel door | `APPS` | the desktop apps, open or not; `Enter` opens one |
| The almanac on the box of the banner | `COMMANDS` | every command, by chapter (`←` `→`), with what it takes and does; `Enter` types the one picked at the prompt and steps into the shell |
| The market stall | `MARKET` | the signed catalogue of the market; picking a package takes `market install <id>` or `market info <id>` to the prompt |
| The jobs board | `JOBS` | the jobs of the jobs of every tab, as `jobs` lists them, each with its tab when there is more than one; `Enter` on a running one brings its tab in front and steps into the shell with `fg <id>` at the prompt |

Everything that lights or moves on the street has a cause in the machine, read from the kernel four times a second:

- Lit windows in the towers: the rate of context switches, on a log scale.
- Sparks that arc between lit windows, and the monitor of the console changing face: surges of IPC messages.
- The street lights: network traffic, one lamp each way, held ten seconds after the last of it.
- Steam from the vent of the console, and the speed of the lights of the signboard: how busy the processors are.
- The sign of the hotel: the apps open on the machine.
- The jobs board lights and the words across its screen: the jobs running in any of the tabs of the console, each command in turn.
- The beacon on the antenna of the console: green while the Nym mixnet holds a gateway, amber and blinking while it has none, red while its client is not running.

A machine at its usual pace gives a still street, but for the breath of the runner.

## The prompt

The prompt reads `nonos@nonos ~/workspace/project main 1 job %`: who and where you are, then the git branch when the working directory or one up to four levels above it holds a `.git` (the first seven characters of the commit when no branch is checked out), then how many jobs run in the background, when any do. Each part shows only when it says something; on a narrow window the job count goes first, then the branch, and the path keeps its room. The `%` is green after a command that worked and red after one that failed. The branch is read again after every line you run.

## Tabs and windows

- The window opens at 1240 by 720 pixels, centred below the menu bar on a 1920 by 1080 screen: about 130 columns and 30 rows. On a smaller screen it opens as large as fits, centred. The prompt sits on the line under the last output and moves down with it until the window is full.
- `Ctrl+Alt+T` brings the Terminal forward from anywhere on the desktop, or opens it, and so does a click on the brand at the left of the menu bar ([`userland/capsule_desktop_shell/src/server/terminal_reach.rs:39-43`](../../userland/capsule_desktop_shell/src/server/terminal_reach.rs#L39-L43 "brand_press")). The label of an app typed at the prompt opens that app; see [Opening apps](desktop.md#opening-apps).
- `F12` drops the window down under the menu bar, the full width of the screen and 45% of its height, drawn whole before it shows; `F12` again, or `Esc` on an empty line with nothing else open, puts it back where it was. `F12` is the even of the drop-down while a program runs.
- A new tab opens on a splash: the NONOS banner, the system facts with a `start` row naming `help`, `Tab`, `Ctrl+R` and `Ctrl+K`, and, when the window is wide enough, the same slashed zero drawn at the resolution of the screen itself.
- A window holds up to nine tabs. `Ctrl+Shift+T` opens one, `Ctrl+Shift+W` closes one, `Ctrl+PgUp` and `Ctrl+PgDn` switch, and `Ctrl+1` to `Ctrl+9` jump to a tab.
- `Ctrl+Shift+D` splits the window: a new tab opens beside the one you were in, each pane with its own size, so a program in it sees its own rows and columns. The pane with the keys has a line of the accent along its top; `Ctrl+Shift+Left` and `Ctrl+Shift+Right`, or a click, give the keys to the other. `Ctrl+Shift+D` again shows one tab; closing the tab of a pane leaves the other in front.
- Closing a tab, or the window, sends SIGTERM to every program that tab started. Closing the last tab closes the window.
- `Ctrl+B` shows or hides the side rail. `Ctrl+K` opens a palette that filters, as you type, twelve common commands, the last twelve lines run in this tab, the open tabs, and a few actions: a new tab, the side rail, the theme picker, and split side by side. `Enter` picks, `Esc` closes it.
- `Ctrl+=` and `Ctrl+-` change the font size, from scale 1 to 6.
- `theme` switches the colours: `dark`, `dim`, `light` or `abyss`. `theme` alone opens a picker beside the prompt, each theme with swatches of its colours: `Up` and `Down` put each one on the window as you reach it, `Enter` keeps it, and `Esc` goes back to the one you had. On every theme all text, the dimmed hints and times included, is at least 4.5 to 1 against what it is drawn on, the WCAG AA level.

## Editing a line

`help keys` prints a short form of this list. The bar under the prompt names the keys that matter for what you are doing: at the prompt, `Tab`, `Ctrl+R`, `Ctrl+K` and the find and tab keys; in a history search, how to run, step and leave; in the find bar, how to move and close; and while a program runs, `Ctrl+C` to stop it and the copy and paste keys. `Ctrl+K` opens the palette and `Ctrl+Shift+K` cuts to the end of the line.

| Keys | What they do |
|---|---|
| `Ctrl+A`, `Ctrl+E` | Start or end of the line. With the cursor at the end, `Ctrl+E` takes the line history suggests. |
| `Ctrl+F`, `Alt+B`, `Alt+F`, `Ctrl+Left`, `Ctrl+Right` | One character forward, or one word back or forward. |
| `Ctrl+W`, `Alt+D`, `Ctrl+Shift+K`, `Ctrl+U` | Cut a word back, a word forward, to the end of the line, or the whole line. |
| `Ctrl+Y` | Put back what the last cut took. |
| `Ctrl+D`, `Ctrl+H` | Delete the character under the cursor, or the one before it. |
| `Tab` | Complete a command or a path. When several fit and none can be filled in further, they are listed in columns beside the prompt, a path by its last part, up to eight rows with a count of the rest; the next key clears the list, and nothing is written into the scrollback. |
| `Up`, `Down`, `Ctrl+P`, `Ctrl+N` | Walk the history. |
| `Ctrl+R` | Search the history. Press it again for the next match. The prompt says `history` and what you typed, or `no match` when nothing holds it; then `Enter` runs nothing. `Esc` or `Ctrl+C` leaves the search and puts back the line you had. |
| `Ctrl+L` | Empty the scrollback. |
| `Ctrl+V`, `Ctrl+Shift+V`, `Shift+Insert` | Paste. |
| `Ctrl+Shift+C` | Copy the selection, or the line when nothing is selected. |
| `Ctrl+Shift+F` | Find in the scrollback. `Enter` goes to older matches, `Shift+Enter` to newer. |

With the mouse: drag to select, double-click a word, triple-click a line, `Alt`+drag a block. `Ctrl+D` never closes the terminal; `exit` does.

A paste at the prompt takes the first line of the clipboard only, and says `paste: first line only` when it leaves the rest. While a program runs in the foreground, `Ctrl+V` is the key of the program itself, and `Ctrl+Shift+V` pastes to the program instead, up to 16 KiB. The clipboard itself, what it holds and for how long, is on [Copy and paste](desktop-copy-and-paste.md).

History expansion works as in other shells: `!!` is the last command, `!n` the nth, `!text` the last one starting with text. The expanded line is shown before it runs. A reference that matches nothing runs nothing and prints `no matching history entry`.

## Pipes, redirects and chains

`help shell` prints the syntax.

| Syntax | Meaning |
|---|---|
| `a \| b` | Feed the output of `a` to `b`. |
| `a > f`, `a >> f`, `a < f` | Write to, append to, or read from a file. `/dev/null` is nothing. |
| `a && b`, `a \|\| b`, `a ; b` | Run `b` on success, on failure, or always. |
| `a &` | Run `a` in the background. |
| `$name`, `$?` | A shell variable set with `set`, or the last exit status. |

A line holds up to 64 words; a longer one runs nothing and says so, rather than running with its last words dropped.

After a `|`, only ten built-ins read the piped lines: `grep`, `sort`, `uniq`, `cut`, `nl`, `wc`, `head`, `tail`, `tac` and `rev`. Any other command after a `|` stops the pipeline and says so. Redirects also work for Linux programs and the installed tools.

## Background jobs

`a &` starts a job and gives the prompt back. `jobs` lists the jobs, and `fg <id>` brings one to the foreground. Nothing is ever stopped, so `bg <id>` only says that a job runs on.

The built-ins that wait on the network or on an install run as jobs even in the foreground, so the window keeps drawing and `Ctrl+C` is read: `ping`, `install`, `curl` with its other names, `git clone`, and `pkg install` or `pkg remove`.

## What Ctrl+C does

| While | `Ctrl+C` |
|---|---|
| typing a line | Drops the line and prints `^C`. |
| searching the history | Leaves the search and puts the line back as it was. `Esc` does the same. |
| a Linux program runs in the foreground | Sends the byte 0x03 to the terminal of the program, which turns it into SIGINT for the foreground group. The shell stays. |
| an installed tool runs in the foreground | Sends SIGINT (2) to it and ends the job. |
| a built-in job runs | Cancels the job. A `git clone` closes its connection and writes nothing. |

`Ctrl+Shift+C` copies and never interrupts.

`Ctrl+D` on an empty input line ends the input of a Linux program. Any other program has no end of input yet, and the terminal prints `^D (end of input is not delivered to this program)`.

Continued in [Terminal: Built-in commands](terminal-built-in-commands.md).

## See also

- [The desktop](desktop.md)
- [Command-line tools](command-line-tools.md)
- [Files](files.md)
- [Linux programs](linux-programs.md)
- [Local model](local-ai.md)
- [Privacy networks](privacy-network.md)
- [Linux personality](../userland/linux-personality.md)
