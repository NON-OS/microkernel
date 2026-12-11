# aarch64: measured

What the aarch64 build and its esp-capsules image cost and do, measured,
each with the command and the host that gave it. [aarch64](aarch64.md)
holds the port itself.

## The esp-capsules boot under QEMU

The `esp-capsules` cell, built and booted from the repository root with
throwaway keys (`nonos-ci/setup-signing-key.sh`, then
`nonos-ci/scratch-trust-bootstrap.sh`):

```
make nonos-mk-arm-esp SIGNING_KEY=.keys/signing_key_v1.bin \
    ARM_CAPSULES="proof-io ramfs keyring entropy crypto vfs" \
    ARM_KERNEL_EXTRA_FEATURES=capsule-serial-debug
python3 scripts/check_aarch64_boot.py --cell esp-capsules \
    --elf target/aarch64-nonos/release/nonos-kernel --esp target/esp-aarch64 \
    --firmware /usr/share/AAVMF/AAVMF_CODE.fd --vars /usr/share/AAVMF/AAVMF_VARS.fd
```

Under QEMU 8.2 TCG on an x86_64 host, the line proof_io printed read:

```
[BENCH-EL0] syscall 23872 ns, yield 69414 ns, 2000 calls each, counter 62500000 Hz
```

These are emulator figures: they show the path works end to end and
bound nothing on hardware.

## The cost of proving

The same build proves the six capsules, the kernel and the loader with
`nonos-stark-enroll`, which prints a line for each proof and its totals.
Measured on an x86_64 host with 4 vCPUs and 15 GB of RAM, from a clean
checkout, with format 8 proofs at commit 5360fa7449:

```
proofs: 6 total, 0 from the cache, 6 proved, 3 workers, 3.5 s wall, peak RSS 10556 KiB
proofs: 1 total, 0 from the cache, 1 proved, 1 workers, 0.7 s wall, peak RSS 7304 KiB
proofs: 1 total, 0 from the cache, 1 proved, 1 workers, 0.7 s wall, peak RSS 31524 KiB
```

| Proved | Proofs | Format 8 (5360fa7449) | Format 7 (d2795891c7) |
|---|---|---|---|
| capsules | 6 | 3.6 s, 0.8 to 2.6 s a proof, three at a time; 10 MiB | 384 s, about 2 m 10 s a proof, two at a time; 2510 MiB |
| kernel | 1 | 0.7 s; 7 MiB | 77 s; 1343 MiB |
| loader | 1 | 0.7 s; 31 MiB | 94 s; 1375 MiB |
| all | 8 | 5.0 s; 31 MiB | 555 s; 2510 MiB |

The format 7 column came from `getrusage(RUSAGE_CHILDREN)` after each call,
before the tool reported its own. Run again with nothing changed, the
build proves nothing: the records of the capsules and the loader are
current, and the proof of the kernel comes from `target/proof-cache` in 3 ms
(`proof: slot 0 kind Kernel format 8 3 ms peak 7512 KiB cache`).

## Proving at the size of the x86_64 set

`tools/nonos-proving-bench` proves N capsule slots cold, on N distinct
4 KiB inputs under a throwaway enroll key: a slot depends only on the hash
of its binary and its capabilities, so the cost is that of N capsules. On
the same 4-core host, for the 170 slots the x86_64 image carries:

```
tools/nonos-proving-bench --slots 170
```

```
proofs: 170 total, 0 from the cache, 170 proved, 3 workers, 100.1 s wall, peak RSS 32112 KiB
```

A proof took 1.75 s on average, 0.27 to 4.97 s. The same command is step
7 of [the M5 runs](../apple/m5-runs.md).

## See also

- [aarch64](aarch64.md)
- [SME on Apple silicon](../apple/sme.md)
- [Reproducible builds](../build/reproducible-builds.md)
