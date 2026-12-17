# arch_reach_proofs

Host proofs that every architecture is accounted for. Kernel code outside
`src/arch` that only x86_64 gets must say why in `nonos-ci/arch-reach`, line
for line: `cfg-x86_64.txt` for the gates and `arch-x86_64-uses.txt` for the
paths that reach `x86_64::` directly. A capsule that does not build for a user
target says why in `capsules.txt`, once, for a capsule the catalogue has and a
target the tree builds, so an excuse cannot outlive what it excuses.

`ledger` reads the three files, `scan` counts what the kernel source names,
and `check` sets one against the other. The tests run that check on the real
tree, where no line may go unaccounted for and no row may be stale, and on
synthetic trees with each defect planted, including the indirect forms: a
gate written as `not` of the other architectures, and `x86_64::` reached
through a `crate::arch::{}` group. They also hold the std platform layer to
the registers the kernel reads and its thread trampoline to what the spawner
writes, and keep the `capsule_nonos_install` row only while it serves a
path `capsule_install` does not.

Run with `cargo test --release` from this directory. `nix flake check` runs
the same as `proofs-arch_reach_proofs`, with overflow checks on and clippy.
See [the proofs page](../../docs/overview/proving-the-kernel.md).
