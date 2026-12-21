# Check times

The checks a change runs before an image, measured on 2026-12-11 (commit 8932399354) on a 4-core cloud container,
with `CARGO_TARGET_DIR` empty for the first run:

| What | Command | First run | Again, unchanged |
|---|---|---:|---:|
| kernel, x86_64 | `cargo check --release --target x86_64-nonos.json -Zbuild-std=core,alloc -Zbuild-std-features=compiler-builtins-mem` | 104 s | 1 s |
| kernel, aarch64 | the same with `--target aarch64-nonos.json --features nonos-arch-preview` | 42 s | 0 s |
| the flake input list | `python3 tools/nix/inputs.py --check` ([`tools/nix/inputs.py:467`](../../tools/nix/inputs.py#L467 "--check")) | 89 s | |

Both kernel checks together left 424 MB in the target directory. The aarch64
run came second, in the same target directory as the x86_64 one.

## See also

- [Build NONOS](README.md): from clone to boot.
- [toolchain.md](toolchain.md): the target files these checks use.
