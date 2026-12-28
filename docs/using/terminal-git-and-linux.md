# Terminal: neofetch, Linux programs and Git

The Terminal commands that show the machine, start Linux programs and work with Git.

## neofetch

`neofetch` prints the NONOS emblem, the slashed zero of the logo in three dimensions, drawn in 24-bit colour two pixels to a cell, its face lit from the upper left and its side falling to the lower right, beside what the system reports: who and where, the release, the architecture, who signed this terminal, uptime, memory in use against the memory of the machine, the number of processes and the load from the kernel process table, the shell, this terminal size in cells and its theme, then the sixteen colours ([`run.rs:17`](../../userland/capsule_terminal/src/command/builtin/neofetch/run.rs#L17 "neofetch")). A figure the kernel did not give says `unknown` ([`facts.rs:17`](../../userland/capsule_terminal/src/command/builtin/neofetch/facts.rs#L17 "figures")). Sent to a file, it writes the emblem as plain blocks and no colour codes.

## Linux programs

`linux` followed by a program name runs that program through the [Linux personality](../overview/glossary-linux-personality.md#linux-personality) ([`tools.rs:21-22`](../../userland/capsule_terminal/src/command/builtin/help_usage/tools.rs#L21-L22 "linux")). The program reads the keyboard as a terminal. One that draws a full screen reads keys raw, as an xterm would send them ([`fg_keys.rs:19-20`](../../userland/capsule_terminal/src/event/fg_keys.rs#L19-L20 "raw")).

```sh
linux sh
linux python3
```

Not tested in this release.

Which programs ship and which Linux calls are refused is on [Linux programs](linux-programs.md).

## Git

`git` is a client written for NONOS. It works on a repository in the current directory of the file store ([`repo.rs:16`](../../userland/capsule_terminal/src/command/builtin/git/repo.rs#L16 "repository")).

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

- Subcommands: `init`, `clone <url> [branch]`, `config`, `diff`, `fetch`, `merge`, `rebase`, `pull`, `push [url]`, `remote`, `add`, `status`, `log` and `commit -m <msg>` ([`dispatch.rs:32-45`](../../userland/capsule_terminal/src/command/builtin/git/dispatch.rs#L32-L45 "init")).
- Only `https://` addresses. SSH and `git://` are not supported ([`parse.rs:37`](../../userland/nonos_http/src/url/parse.rs#L37 "https")).
- `git clone` fetches only the tip, depth 1, of branch `main` unless you name another, into a folder named after the last part of the address, with `.git` dropped. One response may be at most 64 MiB ([`job_prepare.rs:41`](../../userland/capsule_terminal/src/command/builtin/git/clone/job_prepare.rs#L41 "main"), [`round_trip.rs:40`](../../userland/capsule_terminal/src/git/transport/round_trip.rs#L40 "MAX_RESPONSE")).
- Clone and push leave through the network chosen in Settings. When that network is not running, nothing is sent and the reason is printed ([`run.rs:59`](../../userland/capsule_terminal/src/command/builtin/git/push/run.rs#L59 "Route")).
- `git push` sends a credential the keyring releases for the host. When a server answers HTTP 401 and the keyring released none, it prints `the server wants a credential: add one for this host in the Credentials panel and allow this workbench to use it` ([`with_credential.rs:28-29`](../../userland/capsule_terminal/src/git/transport/with_credential.rs#L28-L29 "WANTS_CREDENTIAL")). This release has no Credentials panel to add one, so a push to a server that asks for a credential does not go through yet. Clone, fetch and pull send no credential, and a 401 to them prints `the server wants a credential, which this does not send yet` ([`fail.rs:50-53`](../../userland/capsule_terminal/src/command/builtin/git/clone/fail.rs#L50-L53 "credential")).
- `git clone` runs as a job and `Ctrl+C` stops it. `git push` does not: the window waits until it ends ([`job.rs:17`](../../userland/capsule_terminal/src/command/builtin/git/clone/job.rs#L17 "job")).
- The repository lives in the file store, in memory. See [Files](files.md) for what survives a reboot.
