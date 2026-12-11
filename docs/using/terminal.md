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

The Terminal first opens on a street, not a prompt: a neon city at dusk in pixel art, drawn from the counters of the machine, along which a runner goes to the places the machine is used from. The shell is one of those places, the console at the west end. The first time, a walkthrough of three steps shows the way to the signboard and the console; `Esc` skips it, and `F1` shows the keys at any time. After that the Terminal opens on the side it was left on: closed from the shell, it opens at the prompt, and `` Ctrl+` `` steps out to the street.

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
| The tall neon sign | `MACHINE` | the machine in numbers: uptime, memory in use, what the files of the file store hold, capsules, CPU and load, context switches, IPC, network traffic, whether the Nym mixnet and Tor are up, and the busiest capsules |
| The hotel door | `APPS` | the apps of the desktop, open or not; `Enter` opens one |
| The almanac on the banner box | `COMMANDS` | every command, by chapter (`←` `→`), with what it takes and does; `Enter` types the one picked at the prompt and steps into the shell |
| The market stall | `MARKET` | the signed catalogue of the market; picking a package takes `market install <id>` or `market info <id>` to the prompt |
| The jobs board | `JOBS` | the jobs of every tab, as `jobs` lists them, each with its tab when there is more than one; `Enter` on a running one brings its tab in front and steps into the shell with `fg <id>` at the prompt |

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

- The window opens at 1240 by 720 pixels, centred between the menu bar and the dock on a 1920 by 1080 screen: about 130 columns and 30 rows. On a smaller screen it opens as large as fits, centred. The prompt sits on the line under the last output and moves down with it until the window is full.
- `Ctrl+Alt+T` brings the Terminal forward from anywhere on the desktop, or opens it.
- `F12` drops the window down under the menu bar, the full width of the screen and 45% of its height, drawn whole before it shows; `F12` again, or `Esc` on an empty line with nothing else open, puts it back where it was. `F12` is the drop-down even while a program runs.
- A new tab opens on a splash: the NONOS banner, the facts of the system with a `start` row naming `help`, `Tab`, `Ctrl+R` and `Ctrl+K`, and, when the window is wide enough, the same slashed zero drawn at the resolution of the screen.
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

A paste at the prompt takes the first line of the clipboard only, and says `paste: first line only` when it leaves the rest. While a program runs in the foreground, `Ctrl+V` is the key of the program, and `Ctrl+Shift+V` pastes to the program instead, up to 16 KiB. The clipboard itself, what it holds and for how long, is on [Copy and paste](desktop.md#copy-and-paste).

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

## Built-in commands

`help` lists the commands in groups, and `help <command>` shows the usage of one command. These are the 70 commands it documents, grouped here much as `help` groups them.

| Files | What it does |
|---|---|
| `ls` | List a directory. `-l` long, `-a` hidden, `-h` human sizes, `-R` recurse, `-t` by time, `-S` by size. |
| `tree` | Draw a directory and everything under it. |
| `cat` | Print files. `-n` numbers the lines. |
| `cd` | Change directory. With no argument, go to `$HOME`, `/home/nonos`. |
| `pwd` | Print the working directory. |
| `mkdir` | Make directories. `-p` makes parents too. |
| `touch` | Create empty files. A file that exists is left as it is. |
| `rm` | Remove. `-r` recurses into directories, `-f` ignores what is missing. |
| `rmdir` | Remove empty directories. |
| `mv` | Move or rename. |
| `cp` | Copy. `-r` recurses into directories. |
| `stat` | Kind, size, write bit and modification time of one path. |
| `find` | Walk a tree, filtering by `-name <pattern>`, `-type f` or `-type d`. |
| `du` | How many bytes the files under a path hold. |

| Text | What it does |
|---|---|
| `head`, `tail` | First or last lines, ten by default, `-n <count>` for another number. |
| `grep` | Search. `-i` ignores case, `-n` numbers, `-r` recurses, `-v` inverts, `-c` counts. No `-r` in a pipe. |
| `wc` | Count lines, words and bytes, with a total for several files. `-l`, `-w`, `-c`. |
| `echo` | Write the arguments back. |
| `sort` | Sort lines. `-n` numeric, `-r` reverse, `-u` unique. |
| `uniq` | Collapse repeated neighbouring lines. `-c` counts each run. |
| `cut` | The nth field of each line. `-d <char>` sets the separator, `-f <n>` the field; a space and field 1 by default. |
| `nl` | Number the lines. |
| `tac` | Reverse the order of the lines. |
| `rev` | Reverse the characters in each line. |

| System and identity | What it does |
|---|---|
| `capsules` | Every running capsule, with the capabilities the kernel granted it. |
| `service <name>` | The port and pid answering a service name. |
| `ps` | Every process in the table of the kernel, with its parent and state. |
| `kill <pid or name> [signal]` | Signal a process, as in `kill browser`. Signal 9 by default. |
| `sys` | Version and build identity together. |
| `battery` | The charge, when the kernel gives one. In this release it prints `No battery` or `Battery status unavailable`, never a charge. |
| `about` | What this terminal is and how it reaches the rest of the system. |
| `version` | The release this terminal was built in, and who signed it. |
| `receipt [--hex]` | Every capsule as the kernel recorded it: measurement, signer, capabilities. |
| `audit [--agent <name>]` | Who can reach the network, storage and devices now, and the signed ceiling that authority came from ([The exposure map](audit.md)). The device column is capability bits, not live grants. |
| `log [word ...]` | the console lines of the kernel, newest last. With words, only the lines naming one. |
| `bench` | Cycle costs of the kernel primitives, as percentiles. |
| `whoami`, `id` | Your name, then this capsule and who the kernel says signed it. |
| `date` | The real-time clock, as year-month-day hour:minute:second UTC. |
| `uptime` | How long the system has run, from the monotonic clock. |
| `latency` | How long the last keys typed in this tab took to reach the screen, from the arrival of the key to the frame it changed being painted: the middle, the 95th percentile and the worst, in milliseconds, over up to 64 keys. A key that changes only the line repaints the input row alone. |

| Network | What it does |
|---|---|
| `ping <host>` | Round trip to a host. Direct network only. |
| `ifconfig` | Interfaces, addresses and link state. |
| `nslookup <name>` | Resolve a name. Direct network only. |
| `curl <url>` | Fetch a URL over the chosen network. `http`, `get` and `fetch` are the same command. |
| `nym` | Mixnet client state: directory, gateway and route. |

| Apps | What it does |
|---|---|
| `market` | `market list`, `market info <id>`, `market install <id>`, `market uninstall <id>`. See [Marketplace](marketplace.md). |
| `install <name> [argv...]` | Verify, load and start the capsule held at `/capsules/<name>.*` in the store. |
| `pkg` | `pkg install <path> [--yes]`, `pkg remove <name>`, `pkg status`. See [Install a package file](marketplace.md#install-a-package-file). |
| `git` | A git client over HTTPS. See [Git](#git). |
| `nox [command]` | The nox command index, or a command by its nox name. |
| `qwen [tier] [question]` | Chat with a Qwen model on this machine, offline. |
| `run <app>`, `open <app>` | Bring the window of an app forward: `files`, `editor`, `settings`, `calc`, `about`, `procs`, `term`. |
| `exec <name> [argv...]` | Load a store capsule as the child of this terminal and run it in the foreground. |

| Shell | What it does |
|---|---|
| `type <name...>`, `which <name...>` | Say which of the four routes a name runs through. |
| `history` | The commands run in this tab. |
| `jobs`, `fg <id>`, `bg <id>` | List, bring forward, or report background jobs. |
| `env` | The shell variables that are set. |
| `set [name value]`, `unset <name>` | List, set or remove a shell variable. |
| `alias [name expansion]`, `unalias <name>` | List, define or remove an alias, as in `alias ll ls -l`. |
| `theme [name]` | Switch the colours of the terminal, or list them. |
| `clear` | Empty the scrollback. |
| `help [command]` | The grouped list, or one command in detail. |
| `exit` | Close this terminal. `quit` is the same. |

The shell also answers to names `help` does not list: `dir` (`ls`), `del` (`rm`), `caps` (`capsules`), `svc` (`service`), `host` (`nslookup`), `ip` (`ifconfig`), `bat` (`battery`), `profile` (`theme`), `commands` (`help`), and the nox names `where`, `in`, `read`, `copy`, `mk` and `move`. It also has `write <file> <text>`, `keep <path>` (see [Files](files.md)), `basename`, `dirname`, `apps`, `display`, `motd`, `neofetch`, and `pull` and `push`, which copy a file from or to a host over plain TCP.

## neofetch

`neofetch` prints the NONOS emblem, the logo slashed zero in three dimensions, drawn in 24-bit colour two pixels to a cell, its face lit from the upper left and its side falling to the lower right, beside what the system reports: who and where, the release, the architecture, who signed this terminal, uptime, memory in use against those of the machine, the number of processes and the load from the process table of the kernel, the shell, this terminal size in cells and its theme, then the sixteen colours. A figure the kernel did not give says `unknown`. Sent to a file, it writes the emblem as plain blocks and no colour codes.

## Linux programs

`linux` followed by a program name runs that program through the [Linux personality](../overview/glossary-linux-personality.md#linux-personality). The program reads the keyboard as a terminal. One that draws a full screen reads keys raw, as an xterm would send them.

```sh
linux sh
linux python3
```

Not tested in this release.

Which programs ship and which Linux calls are refused is on [Linux programs](linux-programs.md).

## Git

`git` is a client written for NONOS. It works on a repository in the current directory of the file store.

```sh
cd /home/nonos/workspace
git clone https://example.org/team/project.git
cd project
write notes.txt remember the backup
git add notes.txt
git commit -m "first note"
git push
```

Not tested in this release.

- Subcommands: `init`, `clone <url> [branch]`, `add`, `status`, `commit -m <msg>`, `log`, `push [url]`, `remote`.
- Only `https://` addresses. SSH and `git://` are not supported, nor are merge and rebase.
- `git clone` fetches only the tip, depth 1, of branch `main` unless you name another, into a folder named after the last part of the address, with `.git` dropped. One response may be at most 64 MiB.
- Clone and push leave through the network chosen in Settings. When that network is not running, nothing is sent and the reason is printed.
- Git cannot send credentials in this release. When a server answers HTTP 401 or 403, git prints `the server wants credentials, which this cannot send yet`. So `git push` works only to a server that takes a push without them.
- `git clone` runs as a job and `Ctrl+C` stops it. `git push` does not: the window waits until it ends.
- The repository lives in the file store, in memory. See [Files](files.md) for what survives a reboot.

## The network a command uses

`curl` and `git` connect through the network chosen in Settings: the Nym mixnet, Tor, or Direct. `ping`, `nslookup` and `push` reach a host directly and cannot cross an anonymity network, so they run only when Direct is chosen. Otherwise they print the reason and `so nothing was sent`. `pull` goes directly when Direct is chosen, and through Tor otherwise, as the download of an install does: an exit there looks up the name and connects, so neither names your machine. When Tor is not running, `pull` prints why and sends nothing; it never falls back to Direct. See [Privacy networks](privacy-network.md).

## What is kept

History, aliases, variables and scrollback live in the memory of the tab and go with it. The theme, the font size and whether the side rail shows are written to `/etc/terminal/prefs.dat`, which outlives a reboot only on a machine where `Keep data across reboots` is on.

## Where this comes from

The source behind the facts above, at the commit in the footer.

- What it is
  - One capsule, no separate shell process: `capsule_terminal` in `userland/capsule_terminal/README.md:5-11`.
  - The four routes `type` names: `describe` in `userland/capsule_terminal/src/command/builtin/which.rs:46-55`.
  - History keeps only `qwen` and the tier: `recorded` in `userland/capsule_terminal/src/command/builtin/qwen/ask.rs:41`.
  - The eight installed tools: `TOOLS` in `userland/capsule_terminal/src/command/builtin/tool.rs:25-34`.
  - The three store tools: `STORE_TOOLS` in `userland/capsule_terminal/src/jobs/classify.rs:173`.
- The street
  - The places, the street words and what drives each light: `userland/nonos_scene/README.md`; the words over each place: `what` in `userland/nonos_scene/src/spot.rs:53-62`.
  - The keys: `World::key` in `userland/capsule_terminal/src/world/keys.rs` and `World::act` in `userland/capsule_terminal/src/world/act.rs`; the words of the walkthrough in `userland/capsule_terminal/src/world/guide_text.rs`.
  - The lines of the signboard: `userland/capsule_terminal/src/world/panel/text.rs`, the networks and the store in `panel/nets.rs` and `panel/nets_ask.rs`.
  - The beacon of the antenna: `userland/nonos_scene/src/beacon.rs`, asked of net.nym in `userland/capsule_terminal/src/world/work/net.rs`.
- The prompt
  - The branch and the job count, and which fit: `branch`, `heads` and `fit` in `userland/capsule_terminal/src/term/prompt_bits.rs`; read after each line by `probe` in `userland/capsule_terminal/src/term/git_probe.rs`.
- Tabs and windows
  - The drop-down: `key` and `rect` in `userland/capsule_terminal/src/term/drop.rs`; the window placed by `RectAsk::step` in `userland/app_skeleton/src/runner/rect_ask.rs`.
  - The split: `halves`, `sides`, `retarget` and `after_close` in `userland/capsule_terminal/src/term/split.rs`.
  - The size and place it opens at: `manifest` in `userland/capsule_terminal/src/term/manifest.rs`.
  - The prompt under the last output: `follow` in `userland/capsule_terminal/src/layout/follow.rs`.
  - Nine tabs at most: `MAX_TABS` in `userland/capsule_terminal/src/term/terminal/tabs.rs:25`.
  - SIGTERM to the programs of a closed tab: `hang_up` in `userland/capsule_terminal/src/jobs/hang_up.rs:27-38`.
  - What the palette lists: `build` in `userland/capsule_terminal/src/palette/index.rs:33-39`.
  - Font scale 1 to 6: `MAX_FONT_SCALE` in `userland/capsule_terminal/src/term/dimensions.rs:26`.
- Editing a line
  - `Esc` leaving a search, and `Enter` running nothing on `no match`: `escape` and `runs` in `userland/capsule_terminal/src/term/search_step.rs`.
  - What the prompt shows while searching: `head` in `userland/capsule_terminal/src/paint/search_head.rs`.
  - The keys list: `KEYS` in `userland/capsule_terminal/src/command/builtin/help_pages.rs`.
  - The keys the bar names in each state: `hints` in `userland/capsule_terminal/src/paint/hint_sets.rs`.
  - `Ctrl+K` opens the palette, `Ctrl+Shift+K` cuts: `opens` in `userland/capsule_terminal/src/term/terminal/palette_key.rs:67-70`.
- Tab list
  - Its columns, rows and place: `grid`, `cell`, `label` and `top` in `userland/capsule_terminal/src/term/complete_list.rs`.
- Pipes, redirects and chains
  - The ten built-ins that read a pipe, `grep` and the rest: `userland/capsule_terminal/README.md:52-57`.
- Background jobs
  - Built-ins that run as jobs: `is_job_command` in `userland/capsule_terminal/src/jobs/classify.rs:47-55`; `network` in `userland/capsule_terminal/src/jobs/classify.rs:123-137`; `package` in `userland/capsule_terminal/src/jobs/classify.rs:150-156`.
- What Ctrl+C does
  - Each case in the table: `interrupt` in `userland/capsule_terminal/src/event/interrupt.rs:25-35`.
- Built-in commands
  - The 70 documented commands: `USAGE` in `userland/capsule_terminal/src/command/builtin/help_one.rs:35`.
  - The other names, `write`, `keep`, `pull` and `push`: `dispatch` in `userland/capsule_terminal/src/command/builtin/nox/dispatch.rs:27-59`.
- neofetch
  - The emblem of the splash: `beside` in `userland/capsule_terminal/src/paint/fetch_emblem.rs`.
  - The emblem: `emblem_shape.rs`, `emblem_light.rs`, `emblem.rs` and `emblem_cell.rs` in `userland/capsule_terminal/src/command/builtin/neofetch/`; the figures: `facts.rs` and `gather.rs` there.
- Git
  - A client written for NONOS: `nonos_git` in `userland/nonos_git/README.md:3-5`.
  - The subcommands: `usage` in `userland/capsule_terminal/src/command/builtin/git/dispatch.rs:54-56`.
  - 64 MiB per response: `MAX_RESPONSE` in `userland/capsule_terminal/src/command/builtin/git/clone/job.rs:49`.
  - The credentials message: `say_failure` in `userland/capsule_terminal/src/command/builtin/git/clone/fail.rs:40-51`.
- The network a command uses
  - The refusal that ends `so nothing was sent`: `refusal_line` in `userland/capsule_terminal/src/command/builtin/direct_gate.rs:46-54`.
- Colour
  - The keys of the picker: `Pick::key` in `userland/capsule_terminal/src/term/theme_pick.rs`.
  - The text of every theme at 4.5 to 1 or more: `contrast_tests.rs` in `userland/terminal_line_proofs/src/paint/`.
- What is kept
  - The kept preferences: `load` and `save` in `userland/capsule_terminal/src/term/prefs/store.rs:32-49`.

## See also

- [The desktop](desktop.md)
- [Command-line tools](command-line-tools.md)
- [Files](files.md)
- [Linux programs](linux-programs.md)
- [Local model](local-ai.md)
- [Privacy networks](privacy-network.md)
- [Linux personality](../userland/linux-personality.md)
