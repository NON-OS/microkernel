# 0.9.4 pin cost: NON-OS/STARKs f07d003

Row PF-4 of [proofs.md](proofs.md). Each figure names the machine it
was measured on and the command that measured it. A figure is redone
when the pin changes; a figure without its command does not count.

Pin: NON-OS/STARKs `f07d003fbcc54cd8fec45c0d73570050726b4f8c`, the
`starks` input of `flake.lock`.

## Machine

A 4-core x86_64 host, Intel Xeon at 2.30 GHz, 15 GiB of memory, Linux
6.18, idle at the start of each run (load average 0.19), 11 December
2026. Times are wall clock. Peak memory is the resident set of the
prover process from `wait4`.

## Gas

Gas does not depend on the machine.

| Call | Gas | Proof | Command |
|---|---:|---:|---|
| one verify of the pinned transfer `spec/t1`, a whole transaction on Osaka rules | 2,256,628 | 51,626 B | `python3 evm/redteam_chain.py --anvil <anvil> --forged 1000` |

The same run sent 1,000 forged proofs as transactions: 1,000 reverted,
0 accepted. anvil 1.8.6. The split between calldata and execution is
in chapter 6, Gas, of the NON-OS/STARKs docs at the pin.

## Proving time and memory: the wallet transfer

The two proofs the wallet makes, the pinned T1 statement and the user
transfer of `spec/t1-user`, nine runs each, each proof checked byte for
byte against the pinned proof.

| Build | Threads | T1 median (min, max) | User median (min, max) | Peak memory |
|---|---:|---:|---:|---:|
| `--features threads` | 4 | 0.456 s (0.395, 0.530) | 0.411 s (0.376, 0.498) | 214 MiB |
| `--features threads` | 2 | 0.751 s (0.680, 0.922) | 0.635 s (0.590, 0.816) | 213 MiB |
| `--features threads` | 1 | 1.236 s (1.180, 1.249) | 1.085 s (1.007, 1.261) | 207 MiB |
| no features | 1 | 4.181 s (4.017, 4.785) | 3.134 s (3.123, 3.688) | 207 MiB |

Command, from the root of the pin:

    cargo build --release -p nox_prove_wasm --example native_time
    cargo build --release -p nox_prove_wasm --features threads \
        --example native_time --target-dir target/thr
    NONOS_PROVER_THREADS=<n> target/thr/release/examples/native_time 9
    target/release/examples/native_time 9

The build without features is the code path of a browser without
shared memory: it runs about 3.4 times slower than the threaded build
at one thread.

## Proving time and memory: the attestation, format 8

`python3 ci/bench.py --root . --only "format 8"`, from the root of the
pin.

| Threads | Memory limit | Time | Peak memory | Proof |
|---:|---:|---:|---:|---:|
| 1 | none | 1.3 s | 9 MB | 112.7 kB |
| 4 | none | 1.8 s | 9 MB | 112.7 kB |
| 4 | 2 GB | 1.3 s | 9 MB | 112.7 kB |

## The older 37-word transfer

`python3 ci/bench.py --root . --only transfer` times `nox_bench`, the
37-word transfer of `spec/wallet-vectors-not-before`, which the pool
does not verify. 117.7 kB proofs; 206.5 s at one thread and 61.5 s at
four, 1.3 GB peak. The wallet does not use this prover.

## The wallet transfer in a browser

Headless Chrome 158 on the same host, from the root of the pin, each
proof equal byte for byte to `spec/t1/proof.bin`:

| Module | Threads | Median | p90 | Command |
|---|---:|---:|---:|---|
| one thread | 1 | 5.770 s | 7.417 s | `node nox_prove_wasm/js/bench.mjs <wasm> 10` |
| shared memory | 1 | 5.193 s | 5.568 s | `node nox_prove_wasm/js/bench-threads.mjs <wasm> 5 1 2 4` |
| shared memory | 2 | 3.063 s | 3.709 s | the same |
| shared memory | 4 | 2.041 s | 2.407 s | the same |

The one-thread module is `cargo build --profile wallet -p nox_prove_wasm
--target wasm32-unknown-unknown`; the shared memory module is
`bash nox_prove_wasm/js/build-threads.sh`. `node nox_prove_wasm/js/check.mjs
<wasm>` proves both pinned statements in wasm and finds each equal to its
pinned proof. A page with cross-origin isolation proves in about 2 s on
four cores; a page without it takes the one-thread module, above 5 s.

## The pool transaction

NON-OS/shielded-pool `146af89`, from `contracts/test`, with
`python3 anvil_gas.py --anvil <anvil>`: the state titanoboa built for each
call set on a fresh anvil chain (Osaka), the same calldata sent as a
transaction, and the two figures equal.

| Transaction | Gas |
|---|---:|
| private transfer, first writes | 2,405,753 |
| private transfer, steady state | 2,363,653 |
| withdrawal through handleOps | 2,637,901 |

## Not measured here

A proof on a phone waits for a named device.
