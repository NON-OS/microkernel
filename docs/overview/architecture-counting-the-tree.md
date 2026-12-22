# Architecture: Counting the tree

Part of [Architecture](architecture.md).

## Counting the tree

The counts on this page come from these commands, run on 2026-12-20 from the
repository root:

```sh
find src -name '*.rs' | wc -l                                  # 7528
find src -name '*.rs' -print0 | xargs -0 cat | wc -l           # 409376
ls -d userland/*/Cargo.toml | wc -l                            # 599
ls userland/*/Capsule.mk | wc -l                               # 191
ls -d userland/capsule_driver_*/ | wc -l                       # 67
ls userland/capsule_driver_*/Capsule.mk | wc -l                # 67
cat mk/*.mk | grep -cE '^-?include .*Capsule.mk'               # 186
cat mk/*.mk | grep -cE '^-?include .*capsule_driver_.*Capsule.mk'   # 64
cat src/syscall/numbers/defs*.rs | grep -c 'tag4(b"'          # 232
grep -c '^\[desc\.' abi/syscalls.toml                        # 232
grep -c ' = 1 << ' src/capabilities/types/defs.rs              # 52
python3 -c "import json; print(len(json.load(open('tools/nix/capsules.json'))))"   # 205
python3 -c "import json; print(sum(e['slug'].startswith('driver-') for e in json.load(open('tools/nix/capsules.json'))))"   # 64
python3 -c "import json; print(sum(e['dir'] == 'userland/linux_userland' for e in json.load(open('tools/nix/capsules.json'))))"   # 19
```

| What | Count |
|---|---|
| Rust files under `src/` | 7,528 |
| Lines in those files | 409,376 |
| Crates directly under `userland/` (directories with a `Cargo.toml`) | 599 |
| Directories under `userland/` with a `Capsule.mk` | 191 |
| `Capsule.mk` files the build includes | 186 |
| Driver capsule directories, `userland/capsule_driver_*` | 67 |
| Those with a `Capsule.mk` | 67 |
| Driver `Capsule.mk` files the build includes | 64 |
| Entries in the build catalogue `tools/nix/capsules.json` | 205 |
| Driver capsules in that catalogue | 64 |
| Linux userland programs in that catalogue | 19 |
| Syscalls, in the kernel table ([defs.rs:12](../../src/syscall/numbers/defs.rs#L12 "tag4")) and in `abi/syscalls.toml` ([`abi/syscalls.toml:299`](../../abi/syscalls.toml#L299 "desc")) | 232 |
| Capability bits, from `CoreExec` up ([defs.rs:20](../../src/capabilities/types/defs.rs#L20 "CoreExec")) | 52 |

## See also

- [Overview](README.md)
- [Design principles](design-principles.md)
- [Threat model](threat-model.md)
- [Kernel](../kernel/README.md)
- [Drivers](../drivers/README.md)
- [Userland](../userland/README.md)
- [Security](../security/README.md)
