# Terminal: Built-in commands

The second part of [Terminal](terminal.md).

`help` lists the commands in groups, and `help <command>` shows the usage of one command. The tables group built-in commands by task.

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
| `hex <text...>`, `hex -d <hex...>` | Join text arguments with single spaces and print their bytes as lowercase hex. With `-d`, decode hex to bytes, ignoring ASCII whitespace. An odd digit count or a non-hex byte fails. |
| `b64 <text...>`, `b64 -d <base64>` | Join text arguments with single spaces and encode their bytes as Base64. With `-d`, decode Base64 to bytes. Invalid input fails. |

| System and identity | What it does |
|---|---|
| `capsules` | Every running capsule, with the capabilities the kernel granted it. |
| `service <name>` | The port and pid answering a service name. |
| `ps` | Every process in the kernel table, with its parent and state. |
| `kill <pid or name> [signal]` | Signal a process, as in `kill browser`. Signal 9 by default. |
| `sys` | Version and build identity together. |
| `battery` | The charge, when the kernel gives one. In this release it prints `No battery` or `Battery status unavailable`, never a charge. |
| `about` | What this terminal is and how it reaches the rest of the system. |
| `version` | The release this terminal was built in, and who signed it. |
| `receipt [--hex]` | Every capsule as the kernel recorded it: measurement, signer, capabilities. |
| `audit [--agent <name>]` | Who can reach the network, storage and devices now, and the signed ceiling that authority came from ([The exposure map](audit.md)). The device column is capability bits, not live grants. |
| `log [word ...]` | The kernel console lines, newest last. With words, only the lines naming one. |
| `bench` | Cycle costs of the kernel primitives, as percentiles. |
| `whoami`, `id` | Your name, then this capsule and who the kernel says signed it. |
| `date` | The real-time clock, as year-month-day hour:minute:second UTC. |
| `rand [count]` | Draw bytes from the kernel and print lowercase hex. The default is 16 bytes. Counts from 1 to 256 are accepted. A bad count or a refused draw fails. |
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
| `pkg` | `pkg install <path> [--yes]`, `pkg remove <name>`, `pkg status`. See [Install a package file](marketplace-install-a-package-file.md). |
| `git` | A git client over HTTPS. See [Git](#git). |
| `nox [command]` | The nox command index, or a command by its nox name. |
| `qwen [tier] [question]` | Chat with a Qwen model on this machine, offline. |
| `run <app>`, `open <app>` | Bring an app window forward: `files`, `editor`, `settings`, `calc`, `about`, `procs`, `term`. |
| `exec <name> [argv...]` | Load a store capsule as this terminal child and run it in the foreground. |

| Shell | What it does |
|---|---|
| `type <name...>`, `which <name...>` | Say which of the four routes a name runs through. |
| `history` | The commands run in this tab. |
| `jobs`, `fg <id>`, `bg <id>` | List, bring forward, or report background jobs. |
| `env` | The shell variables that are set. |
| `set [name value]`, `unset <name>` | List, set or remove a shell variable. |
| `alias [name expansion]`, `unalias <name>` | List, define or remove an alias, as in `alias ll ls -l`. |
| `theme [name]` | Switch the terminal colours, or list them. |
| `clear` | Empty the scrollback. |
| `help [command]` | The grouped list, or one command in detail. |
| `man <command>` | Print the same built-in command page as `help <command>`, with usage and any examples. A missing or unknown name fails. |
| `exit` | Close this terminal. `quit` is the same. |

The shell also answers to names `help` does not list: `dir` (`ls`), `del` (`rm`), `caps` (`capsules`), `svc` (`service`), `host` (`nslookup`), `ip` (`ifconfig`), `bat` (`battery`), `profile` (`theme`), `commands` (`help`), and the nox names `where`, `in`, `read`, `copy`, `mk` and `move`. It also has `write <file> <text>`, `keep <path>` (see [Files](files.md)), `basename`, `dirname`, `apps`, `display`, `motd`, `neofetch`, and `pull` and `push`, which copy a file from or to a host over plain TCP.

## neofetch

`neofetch` prints the NONOS emblem, the slashed zero of the logo in three dimensions, drawn in 24-bit colour two pixels to a cell, its face lit from the upper left and its side falling to the lower right, beside what the system reports: who and where, the release, the architecture, who signed this terminal, uptime, memory in use against the memory of the machine, the number of processes and the load from the kernel process table, the shell, this terminal size in cells and its theme, then the sixteen colours. A figure the kernel did not give says `unknown`. Sent to a file, it writes the emblem as plain blocks and no colour codes.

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
  - One capsule, no separate shell process: `capsule_terminal` in [`userland/capsule_terminal/README.md:5-11`](../../userland/capsule_terminal/README.md#L5-L11 "capsule_terminal").
  - The four routes `type` names: `describe` in [`userland/capsule_terminal/src/command/builtin/which.rs:46-55`](../../userland/capsule_terminal/src/command/builtin/which.rs#L46-L55 "describe").
  - History keeps only `qwen` and the tier: `recorded` in [`userland/capsule_terminal/src/command/builtin/qwen/ask.rs:41`](../../userland/capsule_terminal/src/command/builtin/qwen/ask.rs#L41 "recorded").
  - The eight installed tools: `TOOLS` in [`userland/capsule_terminal/src/command/builtin/tool.rs:31-40`](../../userland/capsule_terminal/src/command/builtin/tool.rs#L31-L40 "TOOLS").
  - The three store tools: `STORE_TOOLS` in [`userland/capsule_terminal/src/jobs/classify_tool.rs:31`](../../userland/capsule_terminal/src/jobs/classify_tool.rs#L31 "STORE_TOOLS").
- The street
  - The places, the words of the street and what drives each light: `userland/nonos_scene/README.md`; the words over each place: `what` in [`userland/nonos_scene/src/spot.rs:53-62`](../../userland/nonos_scene/src/spot.rs#L53-L62 "what").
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
  - Nine tabs at most: `MAX_TABS` in [`userland/capsule_terminal/src/term/terminal/tabs.rs:25`](../../userland/capsule_terminal/src/term/terminal/tabs.rs#L25 "MAX_TABS").
  - SIGTERM to the programs of a closed tab: `hang_up` in [`userland/capsule_terminal/src/jobs/hang_up.rs:32-42`](../../userland/capsule_terminal/src/jobs/hang_up.rs#L32-L42 "hang_up").
  - What the palette lists: `build` in [`userland/capsule_terminal/src/palette/index.rs:33-39`](../../userland/capsule_terminal/src/palette/index.rs#L33-L39 "build").
  - Font scale 1 to 6: `MAX_FONT_SCALE` in [`userland/capsule_terminal/src/term/dimensions.rs:26`](../../userland/capsule_terminal/src/term/dimensions.rs#L26 "MAX_FONT_SCALE").
- Editing a line
  - `Esc` leaving a search, and `Enter` running nothing on `no match`: `escape` and `runs` in `userland/capsule_terminal/src/term/search_step.rs`.
  - What the prompt shows while searching: `head` in `userland/capsule_terminal/src/paint/search_head.rs`.
  - The keys list: `KEYS` in `userland/capsule_terminal/src/command/builtin/help_pages.rs`.
  - The keys the bar names in each state: `hints` in `userland/capsule_terminal/src/paint/hint_sets.rs`.
  - `Ctrl+K` opens the palette, `Ctrl+Shift+K` cuts: `opens` in [`userland/capsule_terminal/src/term/terminal/palette_key.rs:68-70`](../../userland/capsule_terminal/src/term/terminal/palette_key.rs#L68-L70 "opens").
- The list of Tab
  - Its columns, rows and place: `grid`, `cell`, `label` and `top` in `userland/capsule_terminal/src/term/complete_list.rs`.
- Pipes, redirects and chains
  - The ten built-ins that read a pipe, `grep` and the rest: `userland/capsule_terminal/README.md:52-57`.
- Background jobs
  - Built-ins that run as jobs: `is_job_command` in [`userland/capsule_terminal/src/jobs/classify.rs:55-63`](../../userland/capsule_terminal/src/jobs/classify.rs#L55-L63 "is_job_command"); `network` in [`userland/capsule_terminal/src/jobs/classify.rs:68-75`](../../userland/capsule_terminal/src/jobs/classify.rs#L68-L75 "network"); `package` in [`userland/capsule_terminal/src/jobs/classify.rs:71-75`](../../userland/capsule_terminal/src/jobs/classify.rs#L71-L75 "package").
- What Ctrl+C does
  - Each case in the table: `interrupt` in [`userland/capsule_terminal/src/event/interrupt.rs:29-39`](../../userland/capsule_terminal/src/event/interrupt.rs#L29-L39 "interrupt").
- Built-in commands
  - The 70 documented commands: `USAGE` in `userland/capsule_terminal/src/command/builtin/help_one.rs:35`.
  - The other names, `write`, `keep`, `pull` and `push`: `dispatch` in [`userland/capsule_terminal/src/command/builtin/nox/dispatch.rs:24-43`](../../userland/capsule_terminal/src/command/builtin/nox/dispatch.rs#L24-L43 "dispatch").
- neofetch
  - The emblem of the splash: `beside` in `userland/capsule_terminal/src/paint/fetch_emblem.rs`.
  - The emblem: `emblem_shape.rs`, `emblem_light.rs`, `emblem.rs` and `emblem_cell.rs` in `userland/capsule_terminal/src/command/builtin/neofetch/`; the figures: `facts.rs` and `gather.rs` there.
- Git
  - A client written for NONOS: `nonos_git` in [`userland/nonos_git/README.md:3-5`](../../userland/nonos_git/README.md#L3-L5 "nonos_git").
  - The subcommands: `usage` in [`userland/capsule_terminal/src/command/builtin/git/dispatch.rs:62-64`](../../userland/capsule_terminal/src/command/builtin/git/dispatch.rs#L62-L64 "usage").
  - 64 MiB per response: `MAX_RESPONSE` in `userland/capsule_terminal/src/command/builtin/git/clone/job.rs:49`.
  - The credentials message: `say_failure` in [`userland/capsule_terminal/src/command/builtin/git/clone/fail.rs:40-51`](../../userland/capsule_terminal/src/command/builtin/git/clone/fail.rs#L40-L51 "say_failure").
- The network a command uses
  - The refusal that ends `so nothing was sent`: `refusal_line` in [`userland/capsule_terminal/src/command/builtin/direct_gate.rs:47-55`](../../userland/capsule_terminal/src/command/builtin/direct_gate.rs#L47-L55 "refusal_line").
- Colour
  - The keys of the picker: `Pick::key` in `userland/capsule_terminal/src/term/theme_pick.rs`.
  - The text of every theme at 4.5 to 1 or more: `contrast_tests.rs` in `userland/terminal_line_proofs/src/paint/`.
- What is kept
  - The kept preferences: `load` and `save` in [`userland/capsule_terminal/src/term/prefs/store.rs:32-49`](../../userland/capsule_terminal/src/term/prefs/store.rs#L32-L49 "load").

## See also

- [The desktop](desktop.md)
- [Command-line tools](command-line-tools.md)
- [Files](files.md)
- [Linux programs](linux-programs.md)
- [Local model](local-ai.md)
- [Privacy networks](privacy-network.md)
- [Linux personality](../userland/linux-personality.md)
