# Terminal: Built-in commands

The commands built into the shell, part of [Terminal](terminal.md).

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
| `git` | A git client over HTTPS. See [Git](terminal-git-and-linux.md#git). |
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

## The network a command uses

`curl` and `git` connect through the network chosen in Settings: the Nym mixnet, Tor, or Direct. `ping`, `nslookup` and `push` reach a host directly and cannot cross an anonymity network, so they run only when Direct is chosen. Otherwise they print the reason and `so nothing was sent`. `pull` goes directly when Direct is chosen, and through Tor otherwise, as the download of an install does: an exit there looks up the name and connects, so neither names your machine. When Tor is not running, `pull` prints why and sends nothing; it never falls back to Direct. See [Privacy networks](privacy-network.md).

## What is kept

History, aliases, variables and scrollback live in the memory of the tab and go with it. The theme, the font size and whether the side rail shows are written to `/etc/terminal/prefs.dat`, which outlives a reboot only on a machine where `Keep data across reboots` is on.

## See also

- [The desktop](desktop.md)
- [Command-line tools](command-line-tools.md)
- [Files](files.md)
- [Linux programs](linux-programs.md)
- [Local model](local-ai.md)
- [Privacy networks](privacy-network.md)
- [Linux personality](../userland/linux-personality.md)
