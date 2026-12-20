# Target kernel: the system-call surface

Today: 196 system calls ([02-syscall-surface-today.md](02-syscall-surface-today.md)). Target: **46**, every one acting on an object named by a capability handle ([07-target-object-model.md](07-target-object-model.md)). The register convention stays (`rax` number, arguments in `rdi, rsi, rdx, r10, r8, r9`, negative errno in `rax`), and so does the FourCC numbering of [`src/syscall/abi/tag.rs:23`](../../src/syscall/abi/tag.rs#L23 "fn"), so the ABI checker scripts keep working.

## Parts

- [The 46 calls, by family](08-target-syscall-surface-calls.md)
- [From the surface of today to the target, checks and compatibility](08-target-syscall-surface-migration.md)
