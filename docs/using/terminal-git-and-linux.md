# Terminal: neofetch, Linux programs and Git

The Terminal commands that show the machine, start Linux programs and work with Git.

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
