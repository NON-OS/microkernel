# `cfg(target_arch)` outside `src/arch` baseline notes

The number in `cfg-target-arch-count.txt` is the count of lines matching
`cfg(target_arch` under `src/`, excluding `src/arch/`, as the static gate
measures it:

```
grep -rn 'cfg(target_arch' src --include='*.rs' | grep -v '^src/arch/' | wc -l
```

The baseline is shrink-only. It must not grow without an entry here that
names the new sites and why they are not arch-leaks.

## Current value: 217

The stale value was 116. It did not grow because arch-leaks crept in; it
grew because the tree gained real aarch64 and riscv64 support (the
`nonos-arch-preview` targets) after 116 was recorded, and every portable
code path that behaves differently per arch carries a `#[cfg(target_arch)]`
arm the gate counts. This pass reduced the live count and then recorded the
true remainder.

## Parts

- [What the pass from 234 to 227 removed, and the breakdown of the 227](cfg-target-arch-count-breakdown.notes.md)
- [The shrink track, step by step](cfg-target-arch-count-shrink.notes.md)
