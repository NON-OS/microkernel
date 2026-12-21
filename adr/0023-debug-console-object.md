# ADR 0023: the debug console as a capability object

**Status:** accepted, 2026-12-20. Design only: this record changes no code. It fixes the object `KDBG` of the target surface names, and keeps the routing of private output as it is today.

How to read it. A sentence about the tree as it stands cites the file and line it rests on. A sentence under a heading marked proposed describes code that does not exist.

## Context

The surface page gives `KDBG` a handle, `debug_write(dbg: H, buf: Va, len: u32)` ([`docs/architecture/08-target-syscall-surface.md:118`](../docs/architecture/08-target-syscall-surface.md#L118 "debug_write")). None of the twelve kinds the core numbers names a console ([`src/capabilities/core/types.rs:29-32`](../src/capabilities/core/types.rs#L29-L32 "verdict 11")), so the call needs a kind of its own.

## What the code does today

1. **`MkDebug` needs the Debug class** (bit 8 of the capability word, [`abi/caps.toml:14`](../abi/caps.toml#L14 "DEBUG")) and writes one line of at most 256 bytes ([`src/syscall/microkernel/debug.rs:39-41`](../src/syscall/microkernel/debug.rs#L39-L41 "MAX_LEN")).
2. **Private output never reaches serial.** A terminal run of the Linux personality, or a guest it hosts, sends its line only to its own `stdout` inbox; a build without `capsule-serial-debug`, which no release profile keeps, writes no caller line to serial; the buffer is zeroed after the write ([`src/syscall/microkernel/debug.rs:57-69`](../src/syscall/microkernel/debug.rs#L57-L69 "is_private_run")).

## Decision

1. **A kind of its own.** `KIND_DEBUG` 12, after verdict 11, with one right: bit 0 `Write`. It is made under class Debug (bit 8).
2. **One object, made at boot.** The kernel makes the one Debug object and gives its root capability to init, which copies it to a capsule whose verified class set holds Debug, as for every class. `KNEW` never makes one.
3. **`KDBG(dbg, buf, len)`** needs `Write` on `dbg`. `len` 0 or past 256 bytes is EINVAL, a buffer the caller cannot read is EFAULT, and the call returns the length written.
4. **The routing of today stays, and is the condition of this record.** A private run writes only to its own inbox and never to serial, whatever capability it holds; a build without `capsule-serial-debug` writes no caller line to serial; the kernel copy of the line is zeroed after the write. A capability to the console grants a line to the console, never a way around that routing.

## Why

A console capability replaces a bit any manifest could ask for with an object a supervisor can hand out, narrow or revoke at run time, like every other authority of the target. Keeping the routing in the call, and not in who holds the capability, means no grant can send private text to a serial line that anyone at the machine may read.

## Alternatives

- **The console as a Device.** Rejected: a Device carries config space, BARs and reset, none of which a debug line needs, and giving a capsule a Device capability for a log line would hand it far more than it asks for.
- **No handle, the class alone.** Rejected: the surface page names a handle, and a class cannot be revoked from one process without the others.

## Limits

A new kind is a new constructor of `Formal.Cap.Kind`, so the unit that adds it lands with the formal session. The call reaches files beyond the capability lane (ADR 0017, Limits).

## Check it yourself

```
python3 tools/doc_cite/doc_cite.py adr/0023-debug-console-object.md
python3 tools/doc_style/doc_style.py adr/0023-debug-console-object.md
```
