# Terminal: Built-in commands

The commands built into the shell, part of [Terminal](terminal.md).

`help` lists the commands in groups, each on a row of its own with one plain line, every row narrow enough to read whole on a small screen at the largest text size ([`help_lines.rs:25`](../../userland/capsule_terminal/src/command/builtin/help_lines.rs#L25 "NARROW")). `help <command>` shows the usage of one command ([`help.rs:40`](../../userland/nonos_shell/src/session/help.rs#L40 "man")), broken between words to fit the screen ([`help_one.rs:46`](../../userland/capsule_terminal/src/command/builtin/help_one.rs#L46 "writeln_words")). `Shift+PageUp` reads back to the top of the list. The tables group built-in commands by task.

| Files | What it does |
|---|---|
| `ls` | List a directory. `-l` long, `-a` hidden, `-h` human sizes, `-R` recurse, `-t` by time, `-S` by size ([`files.rs:20`](../../userland/capsule_terminal/src/command/builtin/help_usage/files.rs#L20 "ls")). |
| `tree` | Draw a directory and everything under it ([`files.rs:24`](../../userland/capsule_terminal/src/command/builtin/help_usage/files.rs#L24 "tree")). |
| `cat` | Print files. `-n` numbers the lines ([`files.rs:25`](../../userland/capsule_terminal/src/command/builtin/help_usage/files.rs#L25 "cat")). |
| `cd` | Change directory. With no argument, go to `$HOME`, `/home/nonos` ([`files.rs:26`](../../userland/capsule_terminal/src/command/builtin/help_usage/files.rs#L26 "cd")). |
| `pwd` | Print the working directory ([`files.rs:27`](../../userland/capsule_terminal/src/command/builtin/help_usage/files.rs#L27 "pwd")). |
| `mkdir` | Make directories. `-p` makes parents too ([`files.rs:28`](../../userland/capsule_terminal/src/command/builtin/help_usage/files.rs#L28 "mkdir")). |
| `touch` | Create empty files. A file that exists is left as it is ([`files.rs:29`](../../userland/capsule_terminal/src/command/builtin/help_usage/files.rs#L29 "touch")). |
| `rm` | Remove. `-r` recurses into directories, `-f` ignores what is missing ([`files.rs:31`](../../userland/capsule_terminal/src/command/builtin/help_usage/files.rs#L31 "rm")). |
| `rmdir` | Remove empty directories ([`files.rs:35`](../../userland/capsule_terminal/src/command/builtin/help_usage/files.rs#L35 "rmdir")). |
| `mv` | Move or rename ([`files.rs:36`](../../userland/capsule_terminal/src/command/builtin/help_usage/files.rs#L36 "mv")). |
| `cp` | Copy. `-r` recurses into directories ([`files.rs:37`](../../userland/capsule_terminal/src/command/builtin/help_usage/files.rs#L37 "cp")). |
| `stat` | Kind, size, write bit and modification time of one path ([`files.rs:38`](../../userland/capsule_terminal/src/command/builtin/help_usage/files.rs#L38 "stat")). |
| `find` | Walk a tree, filtering by `-name <pattern>`, `-type f` or `-type d` ([`files.rs:39`](../../userland/capsule_terminal/src/command/builtin/help_usage/files.rs#L39 "find")). |
| `du` | How many bytes the files under a path hold ([`files.rs:40`](../../userland/capsule_terminal/src/command/builtin/help_usage/files.rs#L40 "du")). |

| Text | What it does |
|---|---|
| `head`, `tail` | First or last lines, ten by default, `-n <count>` for another number ([`text.rs:20`](../../userland/capsule_terminal/src/command/builtin/help_usage/text.rs#L20 "head")). |
| `grep` | Search. `-i` ignores case, `-n` numbers, `-r` recurses, `-v` inverts, `-c` counts. No `-r` in a pipe ([`text.rs:30`](../../userland/capsule_terminal/src/command/builtin/help_usage/text.rs#L30 "grep")). |
| `wc` | Count lines, words and bytes, with a total for several files. `-l`, `-w`, `-c` ([`text.rs:35`](../../userland/capsule_terminal/src/command/builtin/help_usage/text.rs#L35 "wc")). |
| `echo` | Write the arguments back ([`text.rs:39`](../../userland/capsule_terminal/src/command/builtin/help_usage/text.rs#L39 "echo")). |
| `sort` | Sort lines. `-n` numeric, `-r` reverse, `-u` unique ([`text.rs:48`](../../userland/capsule_terminal/src/command/builtin/help_usage/text.rs#L48 "sort")). |
| `uniq` | Collapse repeated neighbouring lines. `-c` counts each run ([`text.rs:49`](../../userland/capsule_terminal/src/command/builtin/help_usage/text.rs#L49 "uniq")). |
| `cut` | The nth field of each line. `-d <char>` sets the separator, `-f <n>` the field; a space and field 1 by default ([`text.rs:51`](../../userland/capsule_terminal/src/command/builtin/help_usage/text.rs#L51 "cut")). |
| `nl` | Number the lines ([`text.rs:55`](../../userland/capsule_terminal/src/command/builtin/help_usage/text.rs#L55 "nl")). |
| `tac` | Reverse the order of the lines ([`text.rs:56`](../../userland/capsule_terminal/src/command/builtin/help_usage/text.rs#L56 "tac")). |
| `rev` | Reverse the characters in each line ([`text.rs:57`](../../userland/capsule_terminal/src/command/builtin/help_usage/text.rs#L57 "rev")). |
| `hex <text...>`, `hex -d <hex...>` | Join text arguments with single spaces and print their bytes as lowercase hex. With `-d`, decode hex to bytes, ignoring ASCII whitespace. An odd digit count or a non-hex byte fails ([`crypto.rs:19`](../../userland/capsule_terminal/src/command/builtin/help_usage/crypto.rs#L19 "hex")). |
| `b64 <text...>`, `b64 -d <base64>` | Join text arguments with single spaces and encode their bytes as Base64. With `-d`, decode Base64 to bytes. Invalid input fails ([`crypto.rs:20`](../../userland/capsule_terminal/src/command/builtin/help_usage/crypto.rs#L20 "b64")). |
| `printf <format> [arg...]` | Write the arguments through a format: `%s %d %x %c %%` and the escapes `\n` and `\t`; the format is reused for the rest ([`text.rs:42`](../../userland/capsule_terminal/src/command/builtin/help_usage/text.rs#L42 "printf")). |
| `seq [first [step]] last` | A column of integers, one a line, up or down ([`text.rs:45`](../../userland/capsule_terminal/src/command/builtin/help_usage/text.rs#L45 "seq")). |
| `true`, `false` | Do nothing and succeed, or fail; for `&&` and `\|\|` ([`text.rs:46-47`](../../userland/capsule_terminal/src/command/builtin/help_usage/text.rs#L46-L47 "true")). |
| `hash [-a sha256\|sha512] <text...>` | The digest of the arguments, SHA-256 by default ([`crypto.rs:23`](../../userland/capsule_terminal/src/command/builtin/help_usage/crypto.rs#L23 "hash")). |

| System and identity | What it does |
|---|---|
| `capsules` | Every running capsule, with the capabilities the kernel granted it ([`system.rs:21`](../../userland/capsule_terminal/src/command/builtin/help_usage/system.rs#L21 "capsules")). |
| `service <name>` | The port and pid answering a service name ([`system.rs:25`](../../userland/capsule_terminal/src/command/builtin/help_usage/system.rs#L25 "service")). |
| `ps` | Every process by its name, what it is doing (running, waiting, stopped or ended) and the memory it holds in MB, with its pid; a table where the Terminal is wide enough, else each process on two lines ([`system.rs:26`](../../userland/capsule_terminal/src/command/builtin/help_usage/system.rs#L26 "ps"), [`ps_rows.rs:43`](../../userland/capsule_terminal/src/command/builtin/ps_rows.rs#L43 "state_said")). |
| `kill <pid or name> [signal]` | Signal a process, as in `kill browser`. Signal 9 by default ([`system.rs:28`](../../userland/capsule_terminal/src/command/builtin/help_usage/system.rs#L28 "kill")). |
| `sys` | Version and build identity together ([`system.rs:32`](../../userland/capsule_terminal/src/command/builtin/help_usage/system.rs#L32 "sys")). |
| `nonos dev new NAME LANGUAGE`, `nonos dev grant NAME PHRASE`, `nonos dev confirm CODE` | Start an app of your own from a template, and grant it a capability at the console; see [Build an app](build-an-app.md) ([`system.rs:35`](../../userland/capsule_terminal/src/command/builtin/help_usage/system.rs#L35 "nonos dev")). |
| `attest` | What the loader checked, the hash of the kernel and the one its proof was for ([`crypto.rs:29`](../../userland/capsule_terminal/src/command/builtin/help_usage/crypto.rs#L29 "attest")). |
| `pcr` | The measured-boot hashes alone, one a line ([`crypto.rs:32`](../../userland/capsule_terminal/src/command/builtin/help_usage/crypto.rs#L32 "pcr")). |
| `battery` | The charge as `battery 57%` when the kernel gives one, else `No battery` or `Battery status unavailable` ([`system.rs:38`](../../userland/capsule_terminal/src/command/builtin/help_usage/system.rs#L38 "battery")). |
| `about` | What this terminal is and how it reaches the rest of the system ([`system.rs:39`](../../userland/capsule_terminal/src/command/builtin/help_usage/system.rs#L39 "about")). |
| `version` | The release this terminal was built in, and who signed it ([`system.rs:40`](../../userland/capsule_terminal/src/command/builtin/help_usage/system.rs#L40 "version")). |
| `receipt [--hex]` | Every capsule as the kernel recorded it: measurement, signer, capabilities ([`system.rs:42`](../../userland/capsule_terminal/src/command/builtin/help_usage/system.rs#L42 "receipt")). |
| `audit [--agent <name>]` | Who can reach the network, storage and devices now, and the signed ceiling that authority came from ([The exposure map](audit.md)). The device column is capability bits, not live grants ([`system.rs:47`](../../userland/capsule_terminal/src/command/builtin/help_usage/system.rs#L47 "audit")). |
| `log [word ...]` | The kernel console lines, newest last. With words, only the lines naming one ([`system.rs:52`](../../userland/capsule_terminal/src/command/builtin/help_usage/system.rs#L52 "log")). |
| `bench` | Cycle costs of the kernel primitives, as percentiles ([`net.rs:19`](../../userland/capsule_terminal/src/command/builtin/help_usage/net.rs#L19 "bench")). |
| `whoami`, `id` | Your name, then this capsule and who the kernel says signed it ([`system.rs:57`](../../userland/capsule_terminal/src/command/builtin/help_usage/system.rs#L57 "whoami")). |
| `date` | The real-time clock, as year-month-day hour:minute:second UTC ([`system.rs:58`](../../userland/capsule_terminal/src/command/builtin/help_usage/system.rs#L58 "date")). |
| `rand [count]` | Draw bytes from the kernel and print lowercase hex. The default is 16 bytes. Counts from 1 to 256 are accepted. A bad count or a refused draw fails ([`crypto.rs:26`](../../userland/capsule_terminal/src/command/builtin/help_usage/crypto.rs#L26 "rand")). |
| `uptime` | How long the system has run, from the monotonic clock ([`system.rs:59`](../../userland/capsule_terminal/src/command/builtin/help_usage/system.rs#L59 "uptime")). |
| `latency` | How long the last keys typed in this tab took to reach the screen, from the arrival of the key to the frame it changed being painted: the middle, the 95th percentile and the worst, in milliseconds, over up to 64 keys. A key that changes only the line repaints the input row alone ([`system.rs:60`](../../userland/capsule_terminal/src/command/builtin/help_usage/system.rs#L60 "latency")). |

| Network | What it does |
|---|---|
| `ping <host>` | Round trip to a host. Direct network only ([`system.rs:19`](../../userland/capsule_terminal/src/command/builtin/help_usage/system.rs#L19 "ping")). |
| `ifconfig` | Interfaces, addresses and link state ([`net.rs:20`](../../userland/capsule_terminal/src/command/builtin/help_usage/net.rs#L20 "ifconfig")). |
| `nslookup <name>` | Resolve a name. Direct network only ([`net.rs:21`](../../userland/capsule_terminal/src/command/builtin/help_usage/net.rs#L21 "nslookup")). |
| `curl <url>` | Fetch a URL over the chosen network. `http`, `get` and `fetch` are the same command ([`net.rs:23`](../../userland/capsule_terminal/src/command/builtin/help_usage/net.rs#L23 "curl")). |
| `nym` | Mixnet client state: directory, gateway and route ([`net.rs:27`](../../userland/capsule_terminal/src/command/builtin/help_usage/net.rs#L27 "nym")). |

| Apps | What it does |
|---|---|
| `market` | `market list`, `market info <id>`, `market install <id>`, `market uninstall <id>`. See [Marketplace](marketplace.md) ([`userland/capsule_terminal/src/command/builtin/help_usage/apps.rs:20`](../../userland/capsule_terminal/src/command/builtin/help_usage/apps.rs#L20 "market")). |
| `install <name> [argv...]` | Verify, load and start the capsule held at `/capsules/<name>.*` in the store ([`userland/capsule_terminal/src/command/builtin/help_usage/apps.rs:22`](../../userland/capsule_terminal/src/command/builtin/help_usage/apps.rs#L22 "install")). |
| `pkg` | `pkg install <path> [--yes]`, `pkg remove <name>`, `pkg status`. See [Install a package file](marketplace-install-a-package-file.md) ([`userland/capsule_terminal/src/command/builtin/help_usage/apps.rs:27`](../../userland/capsule_terminal/src/command/builtin/help_usage/apps.rs#L27 "pkg")). |
| `git` | A git client over HTTPS. See [Git](terminal-git-and-linux.md#git) ([`userland/capsule_terminal/src/command/builtin/help_usage/apps.rs:32`](../../userland/capsule_terminal/src/command/builtin/help_usage/apps.rs#L32 "git")). |
| `nox [command]` | The nox command index, or a command by its nox name ([`userland/capsule_terminal/src/command/builtin/help_usage/apps.rs:36`](../../userland/capsule_terminal/src/command/builtin/help_usage/apps.rs#L36 "nox")). |
| `qwen [tier] [question]` | Chat with a Qwen model on this machine, offline ([`userland/capsule_terminal/src/command/builtin/help_usage/apps.rs:49`](../../userland/capsule_terminal/src/command/builtin/help_usage/apps.rs#L49 "qwen")). |
| `run <app>`, `open <app>` | Bring an app window forward: `files`, `editor`, `settings`, `calc`, `proofs`, `procs`, `term` ([`userland/capsule_terminal/src/command/builtin/help_usage/apps.rs:38`](../../userland/capsule_terminal/src/command/builtin/help_usage/apps.rs#L38 "run")). |
| `exec <name> [argv...]` | Load a store capsule as this terminal child and run it in the foreground ([`userland/capsule_terminal/src/command/builtin/help_usage/apps.rs:44`](../../userland/capsule_terminal/src/command/builtin/help_usage/apps.rs#L44 "exec")). |

| Shell | What it does |
|---|---|
| `type <name...>`, `which <name...>` | Say which of the four routes a name runs through ([`jobs.rs:19`](../../userland/capsule_terminal/src/command/builtin/help_usage/jobs.rs#L19 "type")). |
| `history` | The commands run in this tab ([`jobs.rs:21`](../../userland/capsule_terminal/src/command/builtin/help_usage/jobs.rs#L21 "history")). |
| `jobs`, `fg [id]`, `bg [id]` | List the jobs, bring one to the front, or let one `Ctrl+Z` paused run on behind the prompt ([`jobs.rs:22`](../../userland/capsule_terminal/src/command/builtin/help_usage/jobs.rs#L22 "jobs")). |
| `env` | What a program started here is given: the variables set with `export` ([`settings.rs:19`](../../userland/capsule_terminal/src/command/builtin/help_usage/settings.rs#L19 "env")). |
| `export name[=value]` | Gives a variable to every program started here; `NAME=V` before one command gives it to that command alone ([`settings.rs:20`](../../userland/capsule_terminal/src/command/builtin/help_usage/settings.rs#L20 "export")). |
| `set [name value]`, `unset <name>` | List, set or remove a shell variable ([`userland/capsule_terminal/src/command/builtin/help_usage/settings.rs:21`](../../userland/capsule_terminal/src/command/builtin/help_usage/settings.rs#L21 "set")). |
| `alias [name expansion]`, `unalias <name>` | List, define or remove an alias, as in `alias ll ls -l` ([`userland/capsule_terminal/src/command/builtin/help_usage/settings.rs:23`](../../userland/capsule_terminal/src/command/builtin/help_usage/settings.rs#L23 "alias")). |
| `theme [name]` | Switch the terminal colours, or list them ([`userland/capsule_terminal/src/command/builtin/help_usage/settings.rs:25`](../../userland/capsule_terminal/src/command/builtin/help_usage/settings.rs#L25 "theme")). |
| `clear` | Empty the scrollback ([`userland/capsule_terminal/src/command/builtin/help_usage/settings.rs:26`](../../userland/capsule_terminal/src/command/builtin/help_usage/settings.rs#L26 "clear")). |
| `help [command]` | The grouped list, or one command in detail ([`userland/capsule_terminal/src/command/builtin/help_usage/settings.rs:27`](../../userland/capsule_terminal/src/command/builtin/help_usage/settings.rs#L27 "help")). |
| `exit` | Close this terminal. `quit` is the same ([`userland/capsule_terminal/src/command/builtin/help_usage/apps.rs:48`](../../userland/capsule_terminal/src/command/builtin/help_usage/apps.rs#L48 "exit")). |

The shell also answers to names `help` does not list: `dir` (`ls`), `del` (`rm`), `caps` (`capsules`), `svc` (`service`), `host` (`nslookup`), `ip` (`ifconfig`), `bat` (`battery`), `profile` (`theme`), `commands` (`help`), and the nox names `where`, `in`, `read`, `copy`, `mk` and `move` ([`files.rs:44`](../../userland/nonos_shell/src/route/files.rs#L44 "dir")). It also has `write <file> <text>`, `keep <path>` (see [Files](files.md)), `basename`, `dirname`, `apps`, `display`, `motd`, `neofetch`, and `pull` and `push`, which copy a file from or to a host over plain TCP.

## When a file command cannot

A file command that cannot do what was asked says why in one line, in the words of the error and never its number. `cd`, `cat`, `head`, `tail`, `wc` and `grep` name the path as it was typed: `cd: nowhere: No such file or directory`, `cat: notes: Permission denied` ([`fs_said.rs:79`](../../userland/capsule_terminal/src/command/builtin/fs/fs_said.rs#L79 "said")). `rm` and `ls` say what they could not do to it: `rm: cannot remove 'full': Directory not empty`, `ls: cannot access '/locked': Permission denied` ([`fs_said.rs:89`](../../userland/capsule_terminal/src/command/builtin/fs/fs_said.rs#L89 "cannot")). `find`, `tree` and `stat` say it the same way: `find: logs: Permission denied`. `cp` and `mv` name both paths: `mv: cannot move 'notes' to '/locked/notes': Permission denied` ([`mv.rs:50`](../../userland/capsule_terminal/src/command/builtin/fs/mv.rs#L50 "cannot_to")). The words are those strerror gives on Linux; a failure they have no words for reads `Input/output error` ([`fs_said.rs:37`](../../userland/capsule_terminal/src/command/builtin/fs/fs_said.rs#L37 "strerror")).

A name can hold characters a screen would act on or show misleadingly, such as an escape, a line end or a right-to-left mark. The names `ls`, `find` and `tree` list, the file names `grep`, `stat`, `head`, `tail` and `wc` print beside what they found, and the line a file command says when it cannot, show each of them as the line editor does: `^[` for an escape, `^J` for a line end, `<U+202E>` for the mark, and `�` for a byte that is not UTF-8. So one name is always one row, and a name never changes the screen ([`shown.rs:30`](../../userland/nonos_shell/src/edit/shown.rs#L30 "shown")). The command still acts on the bytes of the name itself. A name that starts with `-` reads as a flag, as it does in every shell. Put `--` before it, or write it as `./-name`: `rm -- -rf` removes the file named `-rf` ([`parse.rs:36`](../../userland/nonos_shell/src/flags/parse.rs#L36 "--")).

## The network a command uses

`curl` and `git` connect through the network chosen in Settings: the Nym mixnet, Tor, or Direct. `ping`, `nslookup` and `push` reach a host directly and cannot cross an anonymity network, so they run only when Direct is chosen. Otherwise they print the reason and `so nothing was sent` ([`direct_gate.rs:20-24`](../../userland/capsule_terminal/src/command/builtin/direct_gate.rs#L20-L24 "pull")). `pull` goes directly when Direct is chosen, and through Tor otherwise, as the download of an install does: an exit there looks up the name and connects, so neither names your machine. When Tor is not running, `pull` prints why and sends nothing; it never falls back to Direct ([`run.rs:45`](../../userland/capsule_terminal/src/command/builtin/nox/pull/run.rs#L45 "Tor")). See [Privacy networks](privacy-network.md).

## What is kept

History, aliases, variables and scrollback live in the memory of the tab and go with it ([`types.rs:23`](../../userland/capsule_terminal/src/term/prefs/types.rs#L23 "Prefs")). The theme, the font size and whether the side rail shows are written to `/etc/terminal/prefs.dat`, which outlives a reboot only on a machine where `Keep data across reboots` is on ([`paths.rs:18`](../../userland/capsule_terminal/src/term/prefs/paths.rs#L18 "PREFS")).

## See also

- [The desktop](desktop.md)
- [Command-line tools](command-line-tools.md)
- [Files](files.md)
- [Linux programs](linux-programs.md)
- [Local model](local-ai.md)
- [Privacy networks](privacy-network.md)
- [Linux personality](../userland/linux-personality.md)
