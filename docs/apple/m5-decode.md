# Decode on the M5, beside llama.cpp

Tide prompt and decode rates on the MacBook Air M5 under macOS, beside llama.cpp
CPU and Metal builds, on the same model file, threads and machine. The run
measures the engine Tide carries into NØNOS on Apple silicon, the SME class
among it, before NØNOS boots there; the figure on NØNOS itself follows the
run of row A-11 on the M5 (see [the M5 map](m5-map.md), A-SME).

## What the run needs

- The M5 on mains power, nothing else running, lid open.
- The command line tools of Xcode (`xcode-select --install`), Rust from
  rustup at the version `rust-toolchain.toml` names, and CMake.
- The model: `DeepSeek-R1-Distill-Qwen-7B-Q4_K_M.gguf`, 4,683,073,248
  bytes, the ladder middle member
  ([the ladder](../release/0.9.4-tide-ladder.md)).

## 1. What macOS reports

    sysctl hw.optional.arm.FEAT_SME hw.optional.arm.FEAT_SME2 \
      hw.optional.arm.SME_I8I32 hw.optional.arm.FEAT_SME_FA64 \
      hw.perflevel0.logicalcpu \
      hw.perflevel0.l2cachesize hw.perflevel1.logicalcpu

The SME class needs `FEAT_SME` and `SME_I8I32` at 1. `FEAT_SME_FA64`
says whether FP/SIMD moves are legal in streaming mode; the kernel prints
the same bit as `fa64=` ([`sme_open.rs:122`](../../src/arch/aarch64/fpu/sme_open.rs#L122 "fa64")). The proof-sme cell reads Q0..Q31 with
STP when it is 1, and from the low 128 bits of Z in the saved area when it
is 0, so the cell runs on either core
([`sme_redirect_thread_proof.rs:102`](../../src/arch/aarch64/fpu/sme_redirect_thread_proof.rs#L102 "STP")). On the M5 `perflevel0` is the
four performance cores, `perflevel1` the six efficiency cores
([`sysctl.txt:7`](../hardware/apple-m5-j813-sysctl.txt#L7 "logicalcpu"), [`:16`](../hardware/apple-m5-j813-sysctl.txt#L16 "logicalcpu")).

## 2. The kernels of Tide, class by class

    cargo build --release --manifest-path userland/tide_bench/Cargo.toml \
      --bin tide-kernels --bin tide-run
    userland/tide_bench/target/release/tide-kernels

One row per class this CPU runs: `neon`, `dot` and `sme`
([`Cargo.toml:68`](../../userland/tide_bench/Cargo.toml#L68 "tide"), [`class.rs:58`](../../userland/tide_engine/src/kernels/class.rs#L58 "BUILT")). The `sme` row is
the outer products of the streaming unit. Without it, macOS did not report SME
with its int8 products (step 1); `tide-run ... sme` then stops with
`sme: no such class on this CPU` ([`tide_run.rs:83`](../../userland/tide_bench/src/bin/tide_run.rs#L83 "no")). The second table, 128 activations sixteen
rows at a time, is where SME carries a batch.

## 3. Tide prompt and decode

    M=<dir>/DeepSeek-R1-Distill-Qwen-7B-Q4_K_M.gguf
    P=$(seq -s, 1 512)
    for class in dot sme best; do
      userland/tide_bench/target/release/tide-run "$M" "$P" 128 4 "$class"
    done

Four threads, one per performance core; a 512-token prompt, then 128
tokens decoded greedily. Each run prints the class it ran on, then
`prefill 512 tokens ... (<rate> tok/s); decode 127 tokens ... (<rate>
tok/s)`, which set beside llama-bench `pp512` and `tg128`.

The SME tiles take a batch of at least sixteen activations (four for
Q8_0; [`tiles::tile_from`](../../userland/tide_engine/src/kernels/tiles.rs#L41 "tile_from")): the rows of the prompt, never the single
token a decode step carries. So the prompt rate of the `sme` class is that
of the streaming unit, and its decode rate is that of the `dot` kernels,
which it runs one row at a time ([`arm_sme.rs:22`](../../userland/tide_engine/src/kernels/arm_sme.rs#L22 "dot")). Both classes give the same bits, so the tokens printed on
`out` are the same three times.

## 4. llama.cpp, CPU and Metal

At the commit `tools/nix/sources.txt` pins
([`sources.txt:56`](../../tools/nix/sources.txt#L56 "llama")):

    git -C llama.cpp checkout 00af63567a3ac073919be039db8492f229de5ffc
    cmake -S llama.cpp -B llama.cpp/build-cpu -DCMAKE_BUILD_TYPE=Release \
      -DGGML_NATIVE=ON -DGGML_METAL=OFF
    cmake -S llama.cpp -B llama.cpp/build-metal -DCMAKE_BUILD_TYPE=Release \
      -DGGML_NATIVE=ON
    cmake --build llama.cpp/build-cpu -j --target llama-bench
    cmake --build llama.cpp/build-metal -j --target llama-bench
    llama.cpp/build-cpu/bin/llama-bench -m "$M" -p 512 -n 128 -t 4 -r 3
    llama.cpp/build-metal/bin/llama-bench -m "$M" -p 512 -n 128 -ngl 99 -r 3

`pp512` and `tg128` are llama.cpp prompt and decode rates.

## 5. SME against dot, bit for bit

    cargo build --release --manifest-path userland/tide_bench/Cargo.toml \
      --bin tide-sme-check
    userland/tide_bench/target/release/tide-sme-check

The SME class tiled products against the dot-product class on the
unit of the M5: Q8_0, Q4_K and Q6_K at 16, 32 and 64 activations
([`tide_sme_check.rs:38`](../../userland/tide_bench/src/bin/tide_sme_check.rs#L38 "wave")). It ends `sme against dot: bit-identical` and exits 0, or
names the first difference and exits 1 ([`tide_sme_check.rs:65`](../../userland/tide_bench/src/bin/tide_sme_check.rs#L65 "differ")). This run is the authority for the two classes'
equality: The SME emulation of QEMU 8.2 computes a 4-way SMOPA in the wrong ZA
rows (the probe in [`probe.rs:17`](../../userland/capsule_proof_io/src/tide_class/probe.rs#L17 "SMOPA")),
so no boot cell under it can judge the tiles. Until it passes, the engine
keeps dot ranked above SME ([`class.rs:56`](../../userland/tide_engine/src/kernels/class.rs#L56 "batches")).

## How the run is filed

The output of all five steps, as text, with the macOS version
(`sw_vers`) and the repository commit the bench was built at, is filed in
the results table of the release as row A-11 figures: prompt and decode tokens per
second, Tide by class, then llama.cpp CPU and Metal, with Tide best over
each of llama.cpp two. No other figure is recorded for the M5 until this run.
