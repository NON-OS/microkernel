# The NONOS ABI: How the tables are checked

Part of [The NONOS ABI](README.md).

## How the tables are checked

The numbers, names, gates, layouts, constants and ports in the tables on these
pages are those of the source and of the files in `abi/`. The Meaning cells are
written by hand from the handlers and their comments.

The checks in the tree compare the files in `abi/` with the code:
`check_abi_stable.py` holds every published syscall number, errno and
capability bit to its baseline ([`scripts/check_abi_stable.py:18-20`](../../scripts/check_abi_stable.py#L18-L20 "published syscall number")),
`check_syscall_abi.py` checks that every published syscall reaches its handler
and compares the capability each `[desc.TAG]` block in `abi/syscalls.toml`
publishes with the cap table ([`scripts/check_syscall_abi.py:229-231`](../../scripts/check_syscall_abi.py#L229-L231 "CAP_TABLE")),
`check_syscall_args.py` compares the arguments of each call with its dispatch arm
([`scripts/check_syscall_args.py:17`](../../scripts/check_syscall_args.py#L17 "arguments")), and `check_caps_abi.py` compares
`abi/caps.toml` with the bits the kernel enforces ([`scripts/check_caps_abi.py:17-21`](../../scripts/check_caps_abi.py#L17-L21 "capability ABI")). Run them from the repository root:

```sh
python3 scripts/check_abi_stable.py
python3 scripts/check_syscall_abi.py
python3 scripts/check_syscall_args.py
python3 scripts/check_caps_abi.py
```

Run on 2026-12-23, all four exited 0: 313 published entries and 0 problems,
235 published syscalls reaching a handler, 173 calls checked against their
dispatch arm (62 dispatched another way) with 0 problems, and 52 published
capability bits that agree with the kernel.

## See also

- [Kernel syscalls](../kernel/syscalls.md)
- [Kernel capabilities](../kernel/capabilities.md)
- [The libc](../userland/libc.md)
- [The Linux personality](../userland/linux-personality.md)
- [The broker API for drivers](../drivers/broker-api.md)
- [Writing an app](../userland/writing-an-app.md)
- [abi/syscalls.toml](../../abi/syscalls.toml)
