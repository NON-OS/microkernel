# Terminal built-in commands

Part of the [generated reference](README.md).

117 commands in 9 groups, in the order `help` lists them. `help <command>` prints the usage line.

`python3 tools/doc_ref/doc_ref.py` writes this page from the `help_usage` tables of the Terminal. Edit the source and run it again; `--check` fails when the page and the source differ.

## Files

From `userland/capsule_terminal/src/command/builtin/help_usage/files.rs`.

| Command | Usage | What it does |
|---|---|---|
| `ls` | `ls [-l -a -h -1 -R -t -S] [path...]` | list a directory; -l long, -a hidden, -h human sizes, -R recurse, -t by time, -S by size |
| `tree` | `tree [path]` | draw the shape of a directory and everything under it |
| `cat` | `cat [-n] <file...>` | print files; -n numbers the lines |
| `cd` | `cd [path]` | change directory; no argument goes to $HOME, /home/nonos |
| `pwd` | `pwd` | print the working directory |
| `mkdir` | `mkdir [-p] <dir...>` | make directories; -p makes parents too |
| `touch` | `touch <path...>` | create empty files; a file that exists is left as it is |
| `rm` | `rm [-r -f] <path...>` | remove; -r recurses into directories, -f ignores what is missing |
| `rmdir` | `rmdir <dir...>` | remove empty directories |
| `mv` | `mv <src> <dst>` | move or rename |
| `cp` | `cp [-r] <src> <dst>` | copy; -r recurses into directories |
| `stat` | `stat <path>` | kind, size, write bit and modification time of one path |
| `find` | `find [path] [-name <pat>] [-type f\|d]` | walk a tree, filtering by name or kind |
| `du` | `du [path]` | how many bytes the files under a path hold |

## Text

From `userland/capsule_terminal/src/command/builtin/help_usage/text.rs`.

| Command | Usage | What it does |
|---|---|---|
| `head` | `head [-n <count>] <file...>` | first lines of each file, ten by default; after a pipe, of the piped lines |
| `tail` | `tail [-n <count>] <file...>` | last lines of each file, ten by default; after a pipe, of the piped lines |
| `grep` | `grep [-c -i -n -r -v] <pattern> <path...>` | search; -i ignores case, -n numbers, -r recurses, -v inverts, -c counts; no -r in a pipe |
| `wc` | `wc [-l -w -c] <file...>` | count lines, words, bytes, with a total for several files; after a pipe, the piped lines |
| `echo` | `echo [text...]` | write the arguments back |
| `printf` | `printf <format> [arg...]` | write args through a format: %s %d %x %c %%, escapes \n \t; reuses the format |
| `seq` | `seq [first [step]] last` | a column of integers, one per line, up or down |
| `true` | `true` | do nothing and succeed; for && and \|\| sequencing |
| `false` | `false` | do nothing and fail; for && and \|\| sequencing |
| `sort` | `sort [-n -r -u] [file...]` | sort lines; -n numeric, -r reverse, -u unique |
| `uniq` | `uniq [-c] [file...]` | collapse repeated neighbouring lines; -c counts each run |
| `cut` | `cut [-d <char>] [-f <n>] [file...]` | the n-th field of each line split on the character; a space and field 1 by default |
| `nl` | `nl [file...]` | number the lines |
| `tac` | `tac [file...]` | reverse the order of the lines |
| `rev` | `rev [file...]` | reverse the characters within each line |

## Jobs

From `userland/capsule_terminal/src/command/builtin/help_usage/jobs.rs`.

| Command | Usage | What it does |
|---|---|---|
| `type` | `type <name...>` | say which of the four routes a name runs through |
| `which` | `which <name...>` | the same as type |
| `history` | `history` | the commands this session has run |
| `jobs` | `jobs` | each job, running, paused by Ctrl+Z, or done |
| `fg` | `fg [id]` | bring a job to the front, going on if Ctrl+Z paused it |
| `bg` | `bg [id]` | let a job Ctrl+Z paused run on behind the prompt |

## System

From `userland/capsule_terminal/src/command/builtin/help_usage/system.rs`.

| Command | Usage | What it does |
|---|---|---|
| `ping` | `ping <host>` | round trip to a host |
| `capsules` | `capsules` | every capsule running, by name, with the capabilities the kernel granted it |
| `service` | `service <name>` | the port and pid answering a service name |
| `ps` | `ps` | every process, what it is doing and the memory it holds |
| `kill` | `kill <pid\|name> [signal]` | signal a process by pid, or by name as kill browser; signal 9 by default |
| `sys` | `sys` | version and build identity together |
| `nonos` | `nonos dev new NAME LANGUAGE \| grant NAME PHRASE \| confirm CODE` | start an app of your own from a template, and grant it a capability at the console |
| `battery` | `battery` | charge percentage, or says so when the platform reports none |
| `about` | `about` | what this terminal is and how it reaches the rest of the system |
| `version` | `version` | the release this terminal was built in, and who signed it |
| `receipt` | `receipt [--hex]` | every capsule as the kernel recorded it: measurement, signer, capabilities |
| `audit` | `audit [--agent <name>]` | who can reach the network, storage and devices now, and where that authority came from |
| `log` | `log [word ...]` | the kernel console lines, newest last; with words, only the lines naming one |
| `id` | `id` | the same as whoami |
| `whoami` | `whoami` | the user name, then this capsule and who the kernel says signed it |
| `date` | `date` | the real time clock, as year-month-day hour:minute:second UTC |
| `uptime` | `uptime` | how long this system has been running, from the monotonic clock |
| `latency` | `latency` | how long the last keys took to reach the screen, in ms |

## Settings

From `userland/capsule_terminal/src/command/builtin/help_usage/settings.rs`.

| Command | Usage | What it does |
|---|---|---|
| `env` | `env` | what a program started here is given |
| `export` | `export name[=value]` | for every start here; NAME=V before one: it alone |
| `set` | `set [name value]` | list the shell variables, or set one; use it as $name |
| `unset` | `unset <name>` | remove a shell variable |
| `alias` | `alias [name expansion]` | list the aliases, or define one |
| `unalias` | `unalias <name>` | remove an alias |
| `theme` | `theme [name]` | switch the terminal profile, or list them |
| `clear` | `clear` | empty the scrollback; Ctrl-L does the same |
| `help` | `help [command]` | the grouped list, or one command in detail |

## Net

From `userland/capsule_terminal/src/command/builtin/help_usage/net.rs`.

| Command | Usage | What it does |
|---|---|---|
| `bench` | `bench` | cycle costs of the kernel primitives, as percentiles |
| `ifconfig` | `ifconfig` | interfaces, addresses and link state |
| `nslookup` | `nslookup <name>` | resolve a name through the configured resolver |
| `curl` | `curl <url>` | fetch a URL over the chosen network; http, get and fetch are the same command |
| `nym` | `nym` | mixnet client state: directory, gateway and route |

## Crypto

From `userland/capsule_terminal/src/command/builtin/help_usage/crypto.rs`.

| Command | Usage | What it does |
|---|---|---|
| `hex` | `hex [-d] <text...>` | the bytes as hex, or -d to read hex back to bytes |
| `b64` | `b64 [-d] <text...>` | base64 of the text, or -d to decode base64 |
| `hash` | `hash [-a sha256\|sha512] <text...>` | the digest of the arguments, sha256 by default |
| `rand` | `rand [n]` | n random bytes from the kernel, as hex; sixteen by default |
| `attest` | `attest [export FILE]` | what the loader checked; export writes the kernel's proof to FILE |
| `pcr` | `pcr` | the measured-boot hashes alone, one per line |

## Apps

From `userland/capsule_terminal/src/command/builtin/help_usage/apps.rs`.

| Command | Usage | What it does |
|---|---|---|
| `market` | `market` | the packages the market service offers |
| `install` | `install <name> [argv...]` | verify, load and start the capsule held at /capsules/<name>.* in the store |
| `pkg` | `pkg install <path> [--yes] \| remove <name> \| status` | install a package, remove one, or list what is installed |
| `git` | `git init \| clone <url> \| add \| status \| commit -m <msg> \| log \| push \| remote` | a git client for repositories in the file store, over the chosen network |
| `nox` | `nox [command]` | the nox command index, or a command by its nox name |
| `run` | `run <app>` | bring the window of an app forward: files editor settings calc proofs procs term |
| `open` | `open <app>` | the same as run |
| `exec` | `exec <name> [argv...]` | load a store capsule as a child of this terminal and run it in the foreground |
| `exit` | `exit` | close this terminal; quit is the same |
| `qwen` | `qwen [tier] [question]` | chat with a Qwen model on this machine, offline |

## Tools

From `userland/capsule_terminal/src/command/builtin/help_usage/tools.rs`.

| Command | Usage | What it does |
|---|---|---|
| `linux` | `linux <program> [args...]` | run a Linux program: a BusyBox built-in (sh, ls, dd, sleep...), or one in the store |
| `grex` | `grex <string>...` | a regular expression that matches every string given |
| `tokei` | `tokei [path...]` | lines of code, comments and blanks, by language |
| `pastel` | `pastel <command> [colour...]` | colours: show, convert, mix and pick them |
| `jsonxf` | `jsonxf [-m]` | JSON from stdin pretty-printed, or minified with -m |
| `csview` | `csview [file]` | a CSV file drawn as a table |
| `huniq` | `huniq` | the lines of stdin, each once, in the order first seen |
| `dotenv-linter` | `dotenv-linter [path...]` | mistakes in .env files: duplicate, unordered or malformed keys |
| `rg` | `rg <pattern> <path>...` | ripgrep: the lines of files that match a pattern |
| `sd` | `sd [-F] [-p] <find> <replace> <file>...` | text found and replaced in files, in place; -p shows the change and writes nothing |
| `libc-test` | `libc-test [resume]` | the conformance suite of the C library, one line per test; resume goes on after the last |
| `cpython` | `cpython [script.py] [args...]` | CPython 3.14 on the NØNOS C library |
| `agent` | `agent [--model TIER] <goal>` | plan, write and test Python for a goal |
| `wasm` | `wasm [--dir H[::G]]... module.wasm [args...]` | run a WebAssembly module |
| `test262` | `test262 [options]` | QuickJS run-test262 over the test262 suite |
| `libcxx-test` | `libcxx-test [resume]` | the libc++ tests, one line per test |
| `zig-test` | `zig-test` | seven Zig programs over the NØNOS C library |
| `zig-std` | `zig-std [N \| resume]` | the Zig std test suite, one line per test |
| `lua-test` | `lua-test [N \| resume]` | the Lua test suite, one line per file |
| `ruby-test` | `ruby-test [N \| resume]` | the CRuby tests, one line per case |
| `perl-test` | `perl-test [N \| resume]` | the Perl tests, one line per file |
| `php-test` | `php-test [N \| resume]` | the PHP tests, one line per file |
| `ocaml-test` | `ocaml-test [N \| resume]` | the OCaml tests, one line per file |
| `erlang-test` | `erlang-test [N \| resume]` | the Erlang/OTP tests, one line per case |
| `haskell-test` | `haskell-test [N \| resume]` | the GHC tests, one line per program |
| `elixir-test` | `elixir-test [N \| resume]` | the Elixir tests, one line per file |
| `r-test` | `r-test [N \| resume]` | the R tests, one file per run |
| `swift-embedded-test` | `swift-embedded-test [N \| resume]` | the Embedded Swift tests |
| `cc-test` | `cc-test [N \| resume]` | clang and ld.lld build and run C, one line per step |
| `rustc-test` | `rustc-test [N \| resume]` | rustc and cargo build and run Rust, one line per step |
| `go-std` | `go-std [N \| resume]` | a batch of the Go std tests, one line per package |
| `go-test` | `go-test [args...]` | the go tool, its compiler started by name |
| `java-test` | `java-test [kotlin] [N \| resume]` | the Java runtime tests, one line per case |
| `recon-probe` | `recon-probe --scope FILE [--esegui] [--conferma] [--json] TARGET...` | probe HTTP targets a signed scope allows; a dry run unless --esegui |
