# aarch64: measured

What the aarch64 build and its esp-capsules image cost and do, measured,
each with the command and the host that gave it. [aarch64](aarch64.md)
holds the port itself.

## The esp-capsules boot under QEMU

The `esp-capsules` cell, built and booted from the repository root with
throwaway keys (`nonos-ci/setup-signing-key.sh`, then
`nonos-ci/scratch-trust-bootstrap.sh`), with the capsule list in `ARM_CAPSULES` ([`mk/20-build.mk:1272`](../../mk/20-build.mk#L1272 "ARM_CAPSULES")) and the cell in [check_aarch64_boot.py](../../scripts/check_aarch64_boot.py#L63 "esp-capsules"):

```
make nonos-mk-arm-esp SIGNING_KEY=.keys/signing_key_v1.bin \
    ARM_CAPSULES="proof-io ramfs keyring entropy crypto vfs" \
    ARM_KERNEL_EXTRA_FEATURES=capsule-serial-debug
python3 scripts/check_aarch64_boot.py --cell esp-capsules \
    --elf target/aarch64-nonos/release/nonos-kernel --esp target/esp-aarch64 \
    --firmware /usr/share/AAVMF/AAVMF_CODE.fd --vars /usr/share/AAVMF/AAVMF_VARS.fd
```

Under QEMU 8.2 TCG on an x86_64 host, the line proof_io printed ([el0_bench.rs](../../userland/capsule_proof_io/src/el0_bench.rs#L61 "BENCH-EL0"), [2000 calls](../../userland/capsule_proof_io/src/el0_bench.rs#L26 "N")) read:

```
[BENCH-EL0] syscall 23872 ns, yield 69414 ns, 2000 calls each, counter 62500000 Hz
```

These are emulator figures: they show the path works end to end and
bound nothing on hardware.

## The cost of proving

At commit 5360fa7449 the same build proved the six capsules, the kernel
and the loader with `nonos-stark-enroll`, which prints a line for each proof and its totals ([batch.rs](../../nonos-stark-enroll/src/stark/batch.rs#L69 "total")).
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
build proved nothing: the records of the capsules and the loader were
current, and the proof of the kernel came from `target/proof-cache` ([`mk/00-config.mk:72`](../../mk/00-config.mk#L72 "NONOS_PROOF_CACHE")) in 3 ms
(`proof: slot 0 kind Kernel format 8 3 ms peak 7512 KiB cache`).

A capsule is no longer proved: a tree of capsules alone is enrolled
natively, each trailer its v5 path bound to its slot and no proof made
([`enroll_native`](../../nonos-stark-enroll/src/policy.rs#L42 "enroll_native")), so the capsule row
is a record of the build before that change. The kernel and the loader
are proved in format 8 as above.

## The proofs a machine makes

`tools/nonos-proving-bench` ([its usage](../../tools/nonos-proving-bench#L18 "starks")) times, on the machine it runs on, the T1
transfer (stark8, in a STARKs checkout), the anonymous device proof
(`nonos-device-attest`), each at 1 and 4 threads, and capsule slots as a
comparison: N distinct 4 KiB inputs cost what N capsules cost, since a
slot depends only on the hash of its binary and its capabilities. On the
same 4-core host, the transfer at STARKs 472ebd1:

```
tools/nonos-proving-bench --starks ../STARKs
tools/nonos-proving-bench --only capsules --slots 170
```

| Proof | 1 thread | 4 threads | Check | Size |
|---|---|---|---|---|
| T1 transfer | 1.70 s | 0.69 s | 2.2 ms | 61432 bytes |
| anonymous device proof | 293 s | 85 to 91 s | 14 s at 4 threads, 49 s at 1 | |
| 170 capsule slots, cold | | 100.1 s, three at a time | | 31 MiB peak |

The same commands are step 7 of [the M5 runs](../apple/m5-runs.md).

## See also

- [aarch64](aarch64.md)
- [SME on Apple silicon](../apple/sme.md)
- [Reproducible builds](../build/reproducible-builds.md)
