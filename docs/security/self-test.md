# The self-test: every attack refused, on a booted machine

Part of [Security](README.md).

The self-test boots NONOS three times. In each boot a program tries what an attacker
would try, and the kernel or the gate it attacks refuses. Every attempt prints one line
on the serial console, then `nonos-ci/attack_suite_check.py` reads all three logs, each
on its own. It passes only when every attack in the suite was attempted, every attempt
was refused and said how, and every isolation matrix row has a refusal of its own, with
the errno the gate answers with ([`nonos-ci/attack_suite/judge.py:47`](../../nonos-ci/attack_suite/judge.py#L47 "judge"),
[attempted and refused](../../nonos-ci/attack_suite/judge.py#L61-L65 "expected"), [`nonos-ci/attack_suite/judge.py:69-70`](../../nonos-ci/attack_suite/judge.py#L69-L70 "checked")). It fails on any line that says `ESCAPED`, in whatever
shape, on a guest `BROKEN` summary, and on an `[ATTACK]` line that is no readable
verdict, such as one cut or split on its way
([`ESCAPE_WORD`](../../nonos-ci/attack_suite/attempts.py#L34 "ESCAPE_WORD"),
[`nonos-ci/attack_suite/judge.py:59`](../../nonos-ci/attack_suite/judge.py#L59 "stray_escapes")).

None of it ships. The attacker capsule exists only in the `selftest` build profile, which
boots with the development loader. The kernel refuses to compile the capsule beside
`nonos-release` ([`compile_error`](../../src/userspace/capsule_attack/mod.rs#L22-L23 "cfg")).
The flake refuses its feature beside any loader but `dev-qemu`
([`tools/nix/config.nix:337`](../../tools/nix/config.nix#L337 "assertMsg")). And `CAPSULE_DEV_ONLY` keeps
it out of every make the signing of the lane and every release seal
([`CAPSULE_DEV_ONLY`](../../userland/capsule_attack/Capsule.mk#L33 "CAPSULE_DEV_ONLY"),
[`dev_only`](../../mk/60-nix.mk#L39 "dev_only")).

## Parts

- [Running it, and the three boots](self-test-running.md)
- [The lines each attack prints, and the kernel line beside them](self-test-lines.md)
- [The report, dropped rows, the limits and how the checker is held to account](self-test-report.md)
