# SME on Apple silicon: the proof-sme cell

This page covers running the `proof-sme` boot cell under QEMU and reading
what it prints.

## Running the proof-sme cell

On a host with `qemu-system-aarch64` (8.2 or later), from the tree root:

```
make nonos-mk-arm-proof-sme SIGNING_KEY=.keys/signing_key_v1.bin
python3 scripts/check_aarch64_boot.py --cell proof-sme \
  --elf target/aarch64-nonos/release/nonos-kernel --log /tmp/proof-sme.log
```

Both pass under QEMU 8.2 with `-cpu max`. The kernel line reads
`[SME] svl=64 ezt0=0 smever=0 fa64=1` there, then every `[SME-PROOF]` and
`[SME-REDIRECT]` line ends in `yes` (`zt0=none`, as QEMU has SME1 alone).

The `proof-sme-nofa64` cell boots the same image on a core without
FEAT_SME_FA64 (`-cpu max,sme_fa64=off`), as the M5 may be: the kernel
must say `fa64=0`, and the thread step takes Q from the saved Z
registers instead of reading it in streaming mode:

```
python3 scripts/check_aarch64_boot.py --cell proof-sme-nofa64 \
  --elf target/aarch64-nonos/release/nonos-kernel
```
