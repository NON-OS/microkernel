# Runs on the M5

What only the MacBook Air M5 itself can show, in the order to run it: for
each, where it runs, the command, the output that passes, and what is
filed. Everything else in [the support matrix](support.md) is held off the
target or under QEMU. A run whose output differs from "Passes" is filed as
it came, with the line that differs.

## 1. the boot policy of macOS, before

In macOS, before the install:

    sudo bputil -d > bootpolicy-before.txt

Passes: the file shows Security Mode Full, SIP and Signed System Volume
Enabled, and the other fields [macos-intact.md](macos-intact.md) lists.
File: `bootpolicy-before.txt`.

## 2. The first stage on the panel (A1)

The install is the steps of [install-a1-dev.md](install-a1-dev.md); its
two commands that change the disk, from `tools/nonos-install-mac`
([`main.rs:5`](../../tools/nonos-install-mac/src/main.rs#L5 "prepare"), `--dev-trust` in a development build,
[`cli.rs:40`](../../tools/nonos-install-mac/src/cli.rs#L40 "dev")):

    sudo target/release/nonos-install-mac prepare
    sudo target/release/nonos-install-mac stage --from "$A1" \
        --sha256 <boot.bin SHA-256> --dev-trust "$A1"

then the recovery script in the recoveryOS of NONOS (step 6 there), and a
boot of `NONOS` from the startup options. Passes, on the panel, top left, among other lines and in this order
([`stage/boot.rs:68`](../../nonos-apple-stage1/src/stage/boot.rs#L68 "NONOS"), [`survey.rs:30`](../../nonos-apple-stage1/src/survey.rs#L30 "panel"), [`stage/memory.rs:116`](../../nonos-apple-stage1/src/stage/memory.rs#L116 "arena"),
[`stage/tree.rs:54`](../../nonos-apple-stage1/src/stage/tree.rs#L54 "kernel"), [`stage/stop.rs:35`](../../nonos-apple-stage1/src/stage/stop.rs#L35 "NoKernel")):

    NONOS first stage for Apple silicon
    SoC t0x8142, RAM <base> + <MiB> MiB, AIC3 at <address>, 10 cores
    panel <width>x<height>, depth <32 or 30>, stride <n> bytes
    random-seed <n> bytes
    cores started 9, checked in 9, booting core MPIDR 0x<hex>
    arena at <address>, <n> MiB
    kernel device tree written, <n> bytes

    no kernel is carried; stopped here (status 0x50)

File: the panel lines as text, the commit, `shasum -a 256
boot.bin`, `sw_vers`, and the System Firmware Version.

## 3. the boot policy of macOS, after (A-16)

Back in macOS:

    sudo bputil -d > bootpolicy-after.txt
    diff bootpolicy-before.txt bootpolicy-after.txt

Passes: the diff shows only the policy nonce hashes and the next stage
image hash, which change whenever macOS updates. File: both files.

## 4. The SMC probe (A-PWR)

A boot of the stage carrying a kernel built with the
`nonos-apple-smc-probe` feature. The kernel is built, signed and carried
by the three steps of [release-signing.md](release-signing.md) under the
scratch keys of the A1 run, with the build of step 1 as ([`mk/20-build.mk:1277`](../../mk/20-build.mk#L1277 "ARM_KERNEL_EXTRA_FEATURES"))

    make nonos-mk-arm ARM_KERNEL_EXTRA_FEATURES=nonos-apple-smc-probe

and the `boot.bin` of step 3 is installed as in run 2. Passes, on the
serial port and the panel ([`smc_window.rs:81`](../../src/arch/aarch64/apple/smc_window.rs#L81 "shared")):

    [SMC] shared buffer at 0x<16 hex digits>
    [SMC] RTKit buffer at 0x<16 hex digits> bytes=0x<16 hex digits>

`[SMC] no answer to INITIALIZE` is a result too, and is filed ([`smc_window.rs:86`](../../src/arch/aarch64/apple/smc_window.rs#L86 "INITIALIZE")). File: the
lines as text. The address of the shared buffer places power off.

## 5. Decode and prompt beside llama.cpp (A-11)

In macOS, from a checkout of main: steps 1 to 4 of
[m5-decode.md](m5-decode.md). Passes: `sysctl` shows
`hw.optional.arm.FEAT_SME: 1` and `hw.optional.arm.SME_I8I32: 1`;
`tide-kernels` prints an `sme` row; each `tide-run` ends with
`decode 127 tokens ... tok/s`; each `llama-bench` prints its `pp512` and
`tg128` rows. File: the text of every step, `sw_vers`, the commit.

## 6. SME against dot, bit for bit (A-11)

In macOS, from the same checkout:

    cargo build --release --manifest-path userland/tide_bench/Cargo.toml \
      --bin tide-sme-check
    userland/tide_bench/target/release/tide-sme-check; echo "exit $?"

Passes: nine lines of `0 of <n> differ`, then ([`tide_sme_check.rs:65`](../../userland/tide_bench/src/bin/tide_sme_check.rs#L65 "differ"))

    sme against dot: bit-identical
    exit 0

File: the output. A pass lets the engine rank SME by its measured speed;
any difference, with its first row and activation, goes to the engine.

## 7. Proving on the M5

In macOS, from the same checkout, with the STARKs repository beside it at
ab186e5, which has the NEON and FEAT_SHA3 Keccak:

    git clone https://github.com/NON-OS/STARKs.git ../STARKs
    git -C ../STARKs checkout ab186e5
    (cd ../STARKs && cargo build --release -p t1lab --bins && \
     for lv in best neon scalar; do rm -rf /tmp/t1; \
       env $([ $lv = best ] || echo NONOS_PROVER_SIMD=$lv) NONOS_PROVER_THREADS=4 \
       target/release/emit_t1_transfer /tmp/t1 && diff -r spec/t1 /tmp/t1 && \
       echo "$lv IDENTICAL"; done)
    tools/nonos-proving-bench --starks ../STARKs --simd best,neon,scalar --reps 5
    tools/nonos-proving-bench --only capsules --slots 170

The loop proves the T1 transfer at each SIMD level and compares the bytes
with the specification. The first bench times the transfer at each level
(`best` is FEAT_SHA3 on the M5) and the anonymous device proof, at 1 and 4
threads; the second proves capsule slots as a comparison. Passes: `best
IDENTICAL`, `neon IDENTICAL` and `scalar IDENTICAL`; a `machine:` line
naming Darwin arm64; six lines `transfer, N threads, simd L: median ... s`;
two lines `device, N threads: [DEVICE-PROOF] prove ... ms, verify ... ms`;
then `capsules: proofs: 170 total ... 170 proved` and `capsules: root
verifies` ([`tools/nonos_proving_bench/__main__.py:62`](../../tools/nonos_proving_bench/__main__.py#L62 "machine"), [`capsules.py:66`](../../tools/nonos_proving_bench/capsules.py#L66 "capsules")). File: every output. The 4-core x86_64 figures they are read
against are in [aarch64: measured](../architectures/aarch64-measured.md).
