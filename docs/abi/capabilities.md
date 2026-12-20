# Capabilities

The 52 capability bits of NONOS, 0 to 51 in
[`src/capabilities/types/defs.rs:101`](../../src/capabilities/types/defs.rs#L101 "Enrol") on 2026-12-20: what each one lets a
[capsule](../overview/glossary-boot-root-record.md#capsule) do, which syscalls it admits, and
where else the kernel checks it.

## Parts

- [What a capability is; The bits](capabilities-what-a-capability.md)
- [Checks outside the syscall table; Rules the predicates
  add](capabilities-checks-outside-the.md)
- [Changing capabilities at run time; Groups and delegation; Limits; See
  also](capabilities-changing-capabilities-at.md)
