# The self-test: every attack refused, on a booted machine

Part of [Security](README.md).

The self-test boots NONOS three times. In each boot a program tries what an attacker
would try, and the kernel or the gate it attacks refuses. Every attempt prints one line
on the serial console, then `nonos-ci/attack_suite_check.py` reads all three logs, each
on its own. It passes only when every attack in the suite was attempted, every attempt
was refused and said how, and every isolation matrix row has a refusal of its own, with
the errno the gate answers with. It fails on any line that says `ESCAPED`, in whatever
shape, on a guest `BROKEN` summary, and on an `[ATTACK]` line that is no readable
verdict, such as one cut or split on its way.

None of it ships. The attacker capsule exists only in the `selftest` build profile, which
boots with the development loader. The kernel refuses to compile the capsule beside
`nonos-release` (`src/userspace/capsule_attack/mod.rs`). The flake refuses its feature
beside any loader but `dev-qemu` (`tools/nix/config.nix`). And `CAPSULE_DEV_ONLY` keeps
it out of every make the signing of the lane and every release seal
(`userland/capsule_attack/Capsule.mk`).

## Parts

- [Running it, and the three boots](self-test-running.md)
- [The lines each attack prints, and the kernel line beside them](self-test-lines.md)
- [The report, dropped rows, the limits and how the checker is held to account](self-test-report.md)
