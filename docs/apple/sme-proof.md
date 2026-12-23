# SME on Apple silicon: the proof-sme cell

This page covers running the `proof-sme` boot cell under QEMU and reading
what it prints.

## Running the proof-sme cell

On a host with `qemu-system-aarch64`, from the tree root. The make target
builds the core kernel with `nonos-proof-sme`
([`mk/20-build.mk:1343`](../../mk/20-build.mk#L1343 "nonos-mk-arm-proof-sme")); the script boots the cell
([`scripts/check_aarch64_boot.py:38`](../../scripts/check_aarch64_boot.py#L38 "cell"),
[`cells.py:42`](../../scripts/aarch64_boot_checks/cells.py#L42 "judge_sme")):

```
make nonos-mk-arm-proof-sme SIGNING_KEY=.keys/signing_key_v1.bin
python3 scripts/check_aarch64_boot.py --cell proof-sme \
  --elf target/aarch64-nonos/release/nonos-kernel --log /tmp/proof-sme.log
```

Both pass under QEMU 8.2 with `-cpu max`. The kernel line reads
`[SME] svl=64 ezt0=0 smever=0 fa64=1` there, then every `[SME-PROOF]` and
`[SME-REDIRECT]` line ends in `yes` (`zt0=none`, as QEMU has SME1 alone).
The kernel line is written by
[`say_granted`](../../src/arch/aarch64/fpu/sme_open.rs#L111 "say_granted"), `zt0=none` by
[`sme_redirect_thread_proof.rs:119`](../../src/arch/aarch64/fpu/sme_redirect_thread_proof.rs#L119 "zt0"), and
[`judge_sme`](../../scripts/aarch64_boot_checks/processor_checks.py#L40 "judge_sme") reads them.

The `proof-sme-nofa64` cell boots the same image on a core without
FEAT_SME_FA64 (`-cpu max,sme_fa64=off`,
[`qemu_args.py:31`](../../scripts/aarch64_boot_checks/qemu_args.py#L31 "sme_fa64")), as the M5 may be: the kernel
must say `fa64=0`, and the thread step takes Q from the saved Z
registers instead of reading it in streaming mode
([`judge_sme_nofa64`](../../scripts/aarch64_boot_checks/processor_checks.py#L55 "judge_sme_nofa64")):

```
python3 scripts/check_aarch64_boot.py --cell proof-sme-nofa64 \
  --elf target/aarch64-nonos/release/nonos-kernel
```
