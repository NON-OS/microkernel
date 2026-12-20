# Method: system calls, dead code and citations

How the system calls were counted, dead code found and every citation checked, and where the findings were read from.

## Counting system calls

```sh
grep -c '^\[desc\.' abi/syscalls.toml                                   # 196
awk '/^\[numbers\]/{f=1;next} /^\[/{f=0} f && /=/' abi/syscalls.toml | wc -l   # 196
grep -c 'caps_any' abi/syscalls.toml                                    # 2
```

The router was checked against the table by listing the enum variants of `src/syscall/numbers/defs.rs` and the variants named in `src/syscall/dispatch/router/` and comparing the two sets with `comm`; both hold the same 196 tags. Family counts in [02-syscall-surface-today.md](02-syscall-surface-today.md) come from the per-family number files under `src/syscall/microkernel/numbers/` and the crypto, admin and graphics arms of the router.

## Finding dead code

"Dead" in this review means no path from a live entry point reaches the code; "inert" means a path reaches it and it has no effect (a getter whose setter is never called, a structure built and never read). It was established by grep, in three steps, and every dead verdict that a classification depends on was checked by hand:

1. For a module `m`, search for `crate::<path>::m`, `super::m` and every name `m` re-exports, outside the directory of `m` itself.
2. For each hit, decide whether the calling code is itself live, recursively, back to `kernel_main`, a syscall arm, an interrupt vector or the boot sequence in `src/boot/main/core_init/`.
3. For glob re-exports (`pub use x::*` in `src/arch/mod.rs`, `src/security/mod.rs`, `src/crypto/mod.rs`), search for the exported names one by one.

Grep cannot see paths built by macros. The dead list is therefore strong evidence and not compiler proof; [13-migration-plan.md](13-migration-plan.md) makes "delete, then build every profile" the first step of each deletion, which turns each verdict into a compiler-checked one.

The single live ELF load path was found this way:

```sh
grep -rn 'load_elf_entry_into\|load_elf_executable_into\|load_elf_executable\b' src --include=*.rs | grep -v '^src/elf/'
grep -rn 'crate::elf::' src --include=*.rs | grep -v '^src/elf/'
```

The first finds one call, [`src/elf/loader/global.rs:35`](../../src/elf/loader/global.rs#L35 "init_elf_loader"), plus 63 `debug_tag` strings that only name the function in log text. The second finds the import of that call and `crate::elf::loader::init_elf_loader()` at [`src/kernel_core/init/entry/init_runtime.rs:45`](../../src/kernel_core/init/entry/init_runtime.rs#L45 "init_elf_loader").

## Checking citations

Every `path:line` in these documents was checked by this script, which fails on a missing file or a line past the end of the file. Line content was checked by reading each cited line while writing.

```python
#!/usr/bin/env python3
"""Check every file:line citation in the architecture documents.

Usage: python3 -I checkcites.py <repo-root> <docs-dir>

A citation is a repository-relative path with a recognised extension,
followed by :N, :N-M or :N,M,... Each named file must exist at the
checked-out commit and each cited line must be within the file. Prints
every failure and a summary; exits 1 on any failure."""
import os, re, sys
root, docs = sys.argv[1], sys.argv[2]
pat = re.compile(r'((?:[A-Za-z0-9_.\-]+/)*[A-Za-z0-9_.\-]+\.(?:rs|S|toml|md|json|py|sh|mk|nix|lean|inc|ld|txt|bin|rs\.in)):(\d+(?:-\d+)?(?:,\d+(?:-\d+)?)*)')
fails = 0; seen = 0; files = set()
for dp, dn, fn in os.walk(docs):
    for f in fn:
        if not f.endswith('.md'):
            continue
        doc = os.path.join(dp, f)
        for no, line in enumerate(open(doc, encoding='utf-8'), 1):
            for m in pat.finditer(line):
                path, spec = m.group(1), m.group(2)
                full = os.path.join(root, path)
                seen += 1
                if not os.path.isfile(full):
                    print(f'{doc}:{no}: missing file {path}'); fails += 1; continue
                files.add(path)
                n = sum(1 for _ in open(full, 'rb'))
                for part in spec.split(','):
                    a, _, b = part.partition('-')
                    hi = int(b or a)
                    if int(a) < 1 or hi > n or int(a) > hi:
                        print(f'{doc}:{no}: {path}:{part} out of range (file has {n} lines)'); fails += 1
print(f'{seen} citations, {len(files)} distinct files, {fails} failures')
sys.exit(1 if fails else 0)
```

Run as `python3 -I checkcites.py <repo-root> docs/architecture`.

## The audit repository

The findings were read from `NON-OS/auditing` at commit `0f5e792` (cloned read-only with `GIT_LFS_SKIP_SMUDGE=1 git clone --depth 1`). Its `findings/published/README.md` lists 16 published findings, all open. The locations in the audit itself name commit `b3dd1fa37ce2`; every location this review relies on was re-read at `551bbd34`, and where a line moved, the `551bbd34` line is cited.
