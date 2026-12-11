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
two commands that change the disk, from `tools/nonos-install-mac`:

    sudo target/release/nonos-install-mac prepare
    sudo target/release/nonos-install-mac stage --from "$A1" \
        --sha256 <boot.bin SHA-256> --dev-trust "$A1"

then the recovery script in the recoveryOS of NONOS (step 6 there), and a
boot of `NONOS` from the startup options. Passes, on the panel, top left:

    NONOS first stage for Apple silicon
    SoC t0x8142, RAM <base> + <MiB> MiB, AIC3 at <address>, 10 cores
    panel <width>x<height>, depth <32 or 30>, stride <n> bytes
    random-seed <n> bytes
    cores started 9, checked in 9, booting core MPIDR 0x<hex>
    arena at <address>, <n> MiB
    kernel device tree written, <n> bytes

    no kernel is carried; stopped here (status 0x50)

File: a photograph of the whole panel, the commit, `shasum -a 256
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
The scratch keys of A1 run, with the build of step 1 as

    make nonos-mk-arm ARM_KERNEL_EXTRA_FEATURES=nonos-apple-smc-probe

and the `boot.bin` of step 3 is installed as in run 2. Passes, on the
serial port and the panel:

    [SMC] shared buffer at 0x<16 hex digits>
    [SMC] RTKit buffer at 0x<16 hex digits> bytes=0x<16 hex digits>

`[SMC] no answer to INITIALIZE` is a result too, and is filed. File: a
photograph of the lines. The address of the shared buffer places power off.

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

Passes: nine lines of `0 of <n> differ`, then

    sme against dot: bit-identical
    exit 0

File: the output. A pass lets the engine rank SME by its measured speed;
any difference, with its first row and activation, goes to the engine.

## 7. Proving on the M5

In macOS, from the same checkout:

    tools/nonos-proving-bench --slots 170
    tools/nonos-proving-bench --slots 6

The first proves as many capsule slots as the x86_64 image carries, the
second as many as the aarch64 esp-capsules build. Passes: each run prints
a `machine:` line naming Darwin arm64, a `proofs:` line ending in
`170 proved` or `6 proved` with its wall time and peak RSS, then
`root verifies`. File: both outputs. The 4-core x86_64 figures they are
read against are in [aarch64: measured](../architectures/aarch64-measured.md).
