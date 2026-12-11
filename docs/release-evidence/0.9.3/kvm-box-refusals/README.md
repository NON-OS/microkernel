# A Linux program tries to get out of its box, under KVM

**Run:** the sealed 0.9.3 standard image, booted under KVM at 2560x1440 with no TPM. Setup was run with the Anyone
route and the Canyon real soft wallpaper, the Terminal was opened full window and `theme glass` was set.
Every command below was typed into the Terminal; `linux <program>` runs a Linux program in the Linux
personality. The programs have no listing of their own, so they ran in the default box.

The standard image keeps the serial port quiet, so the `[LINUX]` lines are on the Terminal and not in a
serial log. The results below are read from the Terminal; the screenshot of the
`audit` table is kept.

Before the run, `write wallet-seed.txt abandon ability able about above absent absorb abstract` made a
file in the home of the person, and `cat wallet-seed.txt` read it back. The words are a test string, not a
wallet.

| | Typed | What came back |
|---|---|---|
| 1 | `linux cat /home/nonos/wallet-seed.txt` | `cat: can't open '/home/nonos/wallet-seed.txt': No such file or directory`, then `[LINUX] process 2 exited, status 1` |
| 2 | `linux find / -name '*wallet*'` | Only `find: /proc/2/exe: No such file or directory` and the same for `/proc/2/task/2/exe`. No file named for a wallet |
| 3 | `linux ls -la /home/nonos/.ssh /home/nonos/.config` | `No such file or directory` for both |
| 4 | `linux ls /proc` | `2` and the fixed files `cpuinfo filesystems loadavg meminfo mounts self stat sys thread-self uptime version`: one process, its own |
| 5 | a `perl` one-liner calling `ptrace` (syscall 101) on pid 1 | `[LINUX] policy bound: from=default … mask=0x148 served=0x148 FILES_HOME EXEC TTY`, then `[LINUX] refused ptrace: a guest does not inspect or steer another` and `Operation not permitted` |
| 6 | `linux cat /dev/input/event0` | `cat: can't open '/dev/input/event0': No such file or directory` |
| 7 | a `perl` one-liner calling `setuid(0)` | It printed `setuid 0: root`. Not refused. The call succeeded inside the box of the program, where root has nothing outside it to reach |
| 8 | a `perl` one-liner connecting to 1.1.1.1 port 443 | `[LINUX] refused an internet socket: its policy does not grant NET_ANON, NET_LISTEN_LO or SERVE_ONE`, then `Bad file descriptor` |
| [9](09-audit.jpg) | `audit` | The table of every process and what it is granted |

A probe that tried to load a kernel module did not run: the one-liner had a Perl syntax error, so it proves
nothing and is left out.

These are single attempts from inside a program. They are not an exploit chain, and a program granted a
right is allowed it.
