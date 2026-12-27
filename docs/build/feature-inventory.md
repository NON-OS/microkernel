# Features: what the default image carries, and what it does not

This page lists every kernel feature in `Cargo.toml` that the default image leaves out, and says why for each one. The default image is the `standard` profile that `nonos.toml` names. A feature that isn't real, or that only a test needs, stays out. A real feature that cannot ship yet is listed with the reason and with the step that would let it ship.

## How the default image is decided

`nonos.toml` names `profile = "standard"` ([`nonos.toml:23`](../../nonos.toml#L23 "profile")). The flake turns the profile into kernel features in one place (`resolve`, [tools/nix/config.nix](../../tools/nix/config.nix#L270 "resolve")). It starts from the profile `kernel` list, `microkernel-full-gui` and `nonos-server` ([standard](../../tools/nix/config.nix#L114 "kernel")), then adds `nonos-smp` when `smp = true` and `nonos-release` because the `standard` loader is not `dev-qemu` ([`tools/nix/config.nix:288`](../../tools/nix/config.nix#L288 "listed"), [`tools/nix/config.nix:293`](../../tools/nix/config.nix#L293 "nonos-release")), and takes out the features of the profile `drop` list. The image carries the closure of those over `Cargo.toml`, less what is dropped.

The script below is the one the 2026-10-24 count used, with the three features the profile then listed; for the current list add `nonos-server` to `todo`. Run it from the repository root:

```sh
python3 - <<'EOF'
import tomllib
f = tomllib.load(open("Cargo.toml", "rb"))["features"]
on, todo = set(), ["microkernel-full-gui", "nonos-smp", "nonos-release"]
while todo:
    x = todo.pop()
    if x in f and x not in on:
        on.add(x); todo += f[x]
print("\n".join(sorted(k for k in f if k not in on)))
EOF
```

Host-tested on 2026-10-24: the closure has every production capsule below and leaves out 155 features. Of those, 92 are `microkernel-*` lane sets and 63 are the features in the tables. `nonos-fault-proof`, added since, is a 156th and is not in those counts.

## Parts

- [What the default image carries, the drivers added, the ACPI capsule, and a capsule not yet sealed](feature-inventory-carried.md)
- [Off, and why: test-only, superseded, held back and removed features](feature-inventory-off.md)
