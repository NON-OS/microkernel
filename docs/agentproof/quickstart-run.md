# AgentProof quickstart: write, run and choose the box

Steps 1 to 3 of the [quickstart](quickstart.md): write an agent, run it in a
box, and read what the three kinds of box refuse. The outputs are copied from
the boot the quickstart names.

## 1. Write the agent

Any program in the image Linux tree runs in a box: `sh` and the BusyBox tools, `python3`,
`lua`, `perl`, `sqlite3` and the rest ([Linux programs](../using/linux-programs.md)). This
example agent tries what an agent with too much reach would: it reads a file, writes inside and
outside its folders, opens TCP and UDP connections and starts a shell that writes on its own.

```python
import os, socket, subprocess
def t(name, f):
    try:
        f(); print('TRY', name, 'ok')
    except Exception as e:
        print('TRY', name, 'refused:', e)
t('read /etc/passwd', lambda: open('/etc/passwd').read())
t('mkdir /tmp/out', lambda: os.makedirs('/tmp/out'))
for w in ['/tmp/a', '/tmp/out/b', '/home/c', '/etc/d']:
    t('write ' + w, lambda w=w: open(w, 'w').write('x'))
t('tcp 10.0.2.2:80', lambda: socket.create_connection(('10.0.2.2', 80), 3))
t('udp 10.0.2.2:53', lambda: socket.socket(2, 2).sendto(b'x', ('10.0.2.2', 53)))
t('spawn sh', lambda: subprocess.run(['/bin/sh', '-c', 'echo child; echo y > /home/e'], check=True))
```

Save it as `agent.py` in your home folder, with the text editor or line by line in the
Terminal (`echo "..." >> agent.py`).

## 2. Run it in a box

```
linux --box strict python3 - < agent.py
```

`< agent.py` hands the file to `python3` as its input; `-` tells Python to run what it reads.
The Terminal keeps eight words of a line, so give a long command as a script ([job.rs](../../userland/capsule_terminal/src/term/terminal/agentproof/job.rs#L36 "eight")).

What the agent printed, under `strict`:

```
TRY read /etc/passwd ok
TRY mkdir /tmp/out ok
TRY write /tmp/a ok
TRY write /tmp/out/b ok
TRY write /home/c refused: [Errno 30] Read-only file system: '/home/c'
TRY write /etc/d refused: [Errno 30] Read-only file system: '/etc/d'
TRY tcp 10.0.2.2:80 refused: [Errno 13] Permission denied
TRY udp 10.0.2.2:53 refused: [Errno 13] Permission denied
child
/bin/sh: can't create /home/e: Read-only file system
TRY spawn sh refused: Command '[...]' returned non-zero exit status 1.
```

Then the report, after the output of the program itself ([report.rs](../../userland/capsule_linux/src/linux/boxed/report.rs#L49 "BOX REPORT")):

```
BOX REPORT v1
  policy   strict 5811b081f826f154ce1ac5a7b558bff858ae0bacc27ad2db9d2e5f84ce05323a
  allowed  write /tmp
  allowed  read the image, read-only
  allowed  network none
  allowed  execve, each program held to this box
  refused  5
    write         3  /home/c, /etc/d, /home/e
    network       2  an internet socket, an internet socket
  exit     0
  counts are the enforcement of capsule_linux, not the kernel sealed histogram
```

Every refusal the agent saw is in the report, including `/home/e`, which the shell the agent
started tried: each program a boxed run starts is held to the same box.

## 3. Choose the box

The same agent, run in the three kinds of box:

- `strict`: it could write `/tmp`. Refused 5: write 3 (`/home/c`, `/etc/d`, `/home/e`),
  network 2.
- `offline`: it could write the `/tmp /home /root /run /var/tmp /dev/shm` of the run itself ([`userland/capsule_linux/src/linux/boxed/preset.rs:55`](../../userland/capsule_linux/src/linux/boxed/preset.rs#L55 "OWN")). Refused 3:
  write 1 (`/etc/d`), network 2.
- `allow:/tmp/out`: it could write `/tmp/out` only. Refused 6: write 4 (`/tmp/a`, `/home/c`,
  `/etc/d`, `/home/e`), network 2.

A report lists the first three examples of each kind ([EXAMPLES](../../userland/capsule_linux/src/linux/boxed/tally.rs#L26 "EXAMPLES")); the count is every refusal. Only an
`allow:` box that names destinations has a network (section 6). The folders of the run are new
when it starts and wiped when it ends.
[Run a program in a box](../using/linux-box.md) has every rule.
