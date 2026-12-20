# nonos_tcb

Measures ring 0 per module and per shipped profile: the code lines rustc
read, the lines that left machine code, the bytes of that code, the crates
linked, and the files and functions that left no machine code in any
profile measured. `tools/nonos-tcb` stays the single file-level count that
`make nonos-mk-tcb` holds to its baseline.

```
python3 -m tools.nonos_tcb measure --profile x86_64-core --out DIR
python3 -m tools.nonos_tcb report DIR [DIR ...] [--dead FILE]
python3 -m tools.nonos_tcb delta [--base REV] [--block]
```

## How it works

- [profiles.py](profiles.py#L28) names the profiles: x86_64 core, the
  x86_64 standard kernel, aarch64 core. The standard features are resolved
  from `Cargo.toml` the way [config.nix](../nix/config.nix#L284) resolves
  them, dropped features taken out by their members.
- [measure.py](measure.py#L45) builds one profile with
  `-Csave-temps --print=link-args` added through `--config`, then runs the
  kernel link again against a copy of the linker script that keeps
  `.debug*`. The linker script in the tree and `build.rs` stay as they are, and
  [same_text](measure.py#L104) refuses a measurement whose `.text` differs
  from the kernel cargo linked.
- [dwarf.py](dwarf.py#L39) joins each line table to its compile unit by
  offset, since DWARF 4 keeps the compile directory in the unit; a
  third-party `src/lib.rs` is never read as `src/lib.rs` of the kernel.
- [symbols.py](symbols.py#L35) reads `nm -S -C` and places each function in
  the file of the line-table row at its first byte.
- [delta.py](delta.py#L60) is the budget of one change: per module, the
  code lines of each `src/` file the change touches, at the merge base and
  at HEAD, read from git alone. `nonos-ci/local-checks.sh` prints it as a
  note; `--block` makes growth fail.
- [functions.py](functions.py#L43) finds the span of each `fn` with a body;
  [report.py](report.py#L75) lists those, and whole files, with no live line
  in any profile.

## Limits

- The numbers are the dev profile, `[optimized + debuginfo]`, labelled as
  such: a release link needs the signing key. Code size differs from the
  release kernel.
- A generic function counts under the crate that writes it, so `Vec`
  methods instantiated for kernel types count under `alloc`.
- "code" counts every non-comment line of a file rustc read, `cfg`-removed
  lines included; "live" counts lines with a line-table row. The two
  measure different things and are not a ratio.
- The function scan reads text. It does not see functions a macro writes,
  and a span read too long can only make a function look live.
- The standard profile needs every capsule binary it embeds built first.
- `delta` counts source, every architecture and feature included, not what
  a profile compiles.

## Check it yourself

```
python3 -m unittest discover -s tools/nonos_tcb -t . -p 'test_*.py'
python3 -m tools.nonos_tcb measure --profile aarch64-core --out /tmp/tcb-arm
python3 -m tools.nonos_tcb report /tmp/tcb-arm --dead /tmp/tcb-arm/dead.txt
```
