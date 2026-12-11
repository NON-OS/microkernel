# Decode on the M5, beside llama.cpp

The decode rate of Tide on the MacBook Air M5 under macOS, beside llama.cpp
CPU and Metal builds, on the same model file, threads and machine. The run
measures the engine Tide carries into NØNOS on Apple silicon, the SME class
among it, before NØNOS boots there; the figure on NØNOS itself follows row
The run of A-11 on the M5 (see [the M5 map](m5-map.md), A-SME).

## What the run needs

- The M5 on mains power, nothing else running, lid open.
- The command line tools of Xcode (`xcode-select --install`), Rust from
  rustup at the version `rust-toolchain.toml` names, and CMake.
- The model: `DeepSeek-R1-Distill-Qwen-7B-Q4_K_M.gguf`, 4,683,073,248
  bytes, the ladder middle member
  ([the ladder](../release/0.9.4-tide-ladder.md)).

## 1. What macOS reports

    sysctl hw.optional.arm.FEAT_SME hw.optional.arm.FEAT_SME2 \
      hw.optional.arm.SME_I8I32 hw.perflevel0.logicalcpu \
      hw.perflevel0.l2cachesize hw.perflevel1.logicalcpu

The SME class needs `FEAT_SME` and `SME_I8I32` at 1. `perflevel0` is the
four performance cores, `perflevel1` the six efficiency cores.

## 2. The kernels of Tide, class by class

    cargo build --release --manifest-path userland/tide_bench/Cargo.toml \
      --bin tide-kernels --bin tide-run
    userland/tide_bench/target/release/tide-kernels

One row per class this CPU runs: `neon`, `dot` and `sme`. The `sme` row is
the outer products of the streaming unit. Without it, macOS did not report SME
with its int8 products (step 1); `tide-run ... sme` then stops with
`sme: no such class on this CPU`. The second table, 128 activations sixteen
rows at a time, is where SME carries a batch.

## 3. Tide decode

    M=<dir>/DeepSeek-R1-Distill-Qwen-7B-Q4_K_M.gguf
    for class in dot sme best; do
      userland/tide_bench/target/release/tide-run "$M" 1,2,3,4 128 4 "$class"
    done

Four threads, one per performance core. Each run prints the class it ran
on and `decode 127 tokens <s> (<rate> tok/s)`. A decode is one token
matrix-vector products, sixteen rows at a time where SME tiles them; the
`sme` class gives the bits of the `dot` class, so the tokens printed on `out`
are the same three times.

## 4. llama.cpp, CPU and Metal

At the commit `tools/nix/sources.txt` pins:

    git -C llama.cpp checkout 00af63567a3ac073919be039db8492f229de5ffc
    cmake -S llama.cpp -B llama.cpp/build-cpu -DCMAKE_BUILD_TYPE=Release \
      -DGGML_NATIVE=ON -DGGML_METAL=OFF
    cmake -S llama.cpp -B llama.cpp/build-metal -DCMAKE_BUILD_TYPE=Release \
      -DGGML_NATIVE=ON
    cmake --build llama.cpp/build-cpu -j --target llama-bench
    cmake --build llama.cpp/build-metal -j --target llama-bench
    llama.cpp/build-cpu/bin/llama-bench -m "$M" -p 512 -n 128 -t 4 -r 3
    llama.cpp/build-metal/bin/llama-bench -m "$M" -p 512 -n 128 -ngl 99 -r 3

`tg128` is the decode rate of llama.cpp, which sets beside Tide `decode`.

## How the run is filed

The output of all four steps, as text, with the macOS version
(`sw_vers`) and the repository commit the bench was built at, goes in the
the results table as row A-11 decode figure: Tide by class, then
llama.cpp CPU and Metal, tokens per second each, with Tide best over each
of llama.cpp two. No other figure is recorded for the M5 until this run.
