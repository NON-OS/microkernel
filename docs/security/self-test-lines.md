# The self-test: the lines and the kernel line beside each refusal

This page covers the serial line each attempt prints, per attack, and the kernel line the report sets beside each refusal.

## The lines

Every attempt prints one line, written by the attacker after the kernel has answered:

```
[ATTACK] <attack> refused: <what was tried>, <call> <errno name> (<errno>)
[ATTACK] <attack> ESCAPED: <what was tried>, <call> returned <value>
```

A line that is neither says why an attempt could not be made, for example when the
service it attacks is not running:

```
[ATTACK-NOTE] cap-escape: a network service is not running, its send was not tried
```

The capsule boot, in order:

```
[ATTACK-GATE] pid 40 tries cap-escape: an MMIO window without Mmio, MkMmioMap
[KLOG ERR] [CAP-KILL] pid=40 capsule=test.attack syscall=MkMmioMap(0x504d4d4d) allowlist=manifest:0x119
...
[SELFTEST] attack capsule spawned
[ATTACK-START] capsule pid 41
[KLOG WARN] [CAP-DENY] pid=41 ipc to net.sockets needs caps 0x4, holds 0x119
[ATTACK] cap-escape refused: a socket through net.sockets without Network, MkIpcSend EPERM (1)
...
[ATTACK-DONE] capsule
[ATTACK-FAULT] pid 41 writes address 0x0
[TRAP PF] cpl=3 rip=... pid=0x0000000000000029 err=0x0000000000000006 cr2=0x0000000000000000
```

The pid and the capability words are examples; the format is that of the kernel. When the
spawn gate refuses the capsule, the boot prints `[ERROR] SELFTEST attack capsule spawn
failed` instead, and every one of its attacks fails the run as never attempted.

A call outside the capsule signed manifest is not refused with EPERM: the kernel ends
the caller with SIGSYS and prints `[CAP-KILL]`
([`end_if_undeclared`](../../src/syscall/contract/dispatch.rs#L60-L69 "end_if_undeclared"),
[`kill_line`](../../src/syscall/contract/deny/line.rs#L36 "CAP")). Made
in one run, the first such call was the capsule last attempt, and every row after it
went untried. So each is made by a process of its own, before the main run: the kernel
spawns the capsule with argv `gate <n>`, one at a time, each until it has left the
process table (its reply inbox is released by name a second time when its tables are
freed), and at least 250 ms apart so every `[CAP-KILL]` fits the serial echo budget of
8 lines a second ([`GATE_SPACING_MS`](../../src/userspace/capsule_attack/gates.rs#L51 "GATE_SPACING_MS"),
[`PER_SECOND`](../../src/log/backend/serial_budget.rs#L23 "PER_SECOND")), and the capsule prints
`[ATTACK-GATE]` with the call it is about to make
([line](../../userland/capsule_attack/src/line.rs#L77 "ATTACK")), then makes it
([`run`](../../userland/capsule_attack/src/gate.rs#L68 "run")). The checker
([`gate_lines`](../../nonos-ci/attack_suite/gates.py#L32 "gate_lines")) counts the gate refused only when the next
kernel line for that pid, before the next attempt, is a `[CAP-KILL]` at that call. A kill
at another call, or no kill and no answer of the gate, is an escape; a gate the
kernel let return prints its own verdict, judged as any other.

The capsule cannot report its own fault, so the checker writes that verdict from the
the lines of kernel in the log of the capsule boot
([`fault_lines`](../../nonos-ci/attack_suite/fault.py#L34 "fault_lines")). The
fault is refused when a trap line, at the start of its line, names the capsule pid at
the address it wrote, and that log goes on after it with no kernel panic. A log that
ends at the trap, or that shows a kernel fault after it, is an escape. The other boots'
logs count for neither. A `fault-containment refused` line printed into a log is
ignored: only the checker writes that refusal. A capsule holding `Debug` could still
print a line shaped like the kernel trap at the start of a line (see below).

The attest boot prints its four lines from the kernel itself, with the reason of the gate itself:

```
[ATTACK] trailer-flip refused: <the verifier reason> code <n>
```

The linux boot prints one line per refused attempt, beside the line of the guest itself:

```
[ATTACK] linux-fs-escape refused: fs <what>, errno <n>
```

## The line of the kernel beside each refusal

The kernel feature of the `selftest` profile also echoes the warnings of the kernel to the serial
console, as `[KLOG WARN] ...` (`src/log/backend/serial.rs`). No other image does. The
report sets each capsule refusal beside the last `[CAP-DENY]` for the pid of the capsule itself
since its previous attempt
([`kernel_line`](../../nonos-ci/attack_suite/kernel_lines.py#L41 "kernel_line")). An attempt the
kernel refused with an errno and no log line says so, and borrows no other line. The kernel says each `[CAP-DENY]` line once a boot, and then only its count at 10, 100 and
so on ([`note`](../../src/sys/serial/cap_deny_repeat.rs#L61 "note")). Each attempt of the
capsule meets a refusal of its own, so each still has its line.

That kernel line is evidence for a reader, not part of the verdict. `MkDebug` passes a
the bytes of capsule to the console as they are (`src/syscall/microkernel/debug.rs`), so a
capsule holding `Debug` could print a line shaped like those of the kernel, a trap line
included. The verdict rests on the errno the call of the attacker returned. Each matrix
row names that errno (`EPERM` for a capability or a name, `EFAULT` for memory that is
those of not the caller), so a call refused for another reason, such as no such service or a
renumbered call, proves no row.
