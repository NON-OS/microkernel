# NØNOS Benchmarks

This directory is the public benchmark evidence root.

Generated benchmark runs are written under `benchmarks/runs/<run-id>/` by the
benchmark workflow and uploaded as GitHub Actions artifacts. Generated run data
is not committed by default; every uploaded run carries its own manifest,
host metadata, raw logs, parsed JSON, CSV metrics, and summary.

Pull-request CI runs the strict host/build/boot benchmark tier. The benchmark
lane provisions scratch trust for the desktop GUI capsule fleet before the boot
test rig runs. A manual workflow dispatch can disable QEMU boot evidence for
host/build-only diagnosis, but the default benchmark lane is expected to
produce boot artifacts.

The benchmark contract is:

- `host.json`: host, toolchain, git, CPU, memory, and QEMU metadata
- `build-verify-fast.json`: build verification wall time and resource usage
- `boot-evidence.json`: bounded boot evidence test rig timing
- `boot-log.json`: parsed serial markers, boot phases, and ZK/capsule status
- `results.jsonl`: normalized benchmark records
- `metrics.csv`: tabular metrics and parsed boot phase samples
- `manifest.json`: SHA-256 manifest for every artifact in the run directory
- `summary.md`: human-readable run summary

Boot latency claims must use parsed `[BENCH]` phase metrics from `boot-log.json`
and `metrics.csv`, not test rig wall time alone.

## What each directory measures

| Directory | What it measures | Release row |
|---|---|---|
| [`autonomy`](autonomy/README.md) | the agents on fifty offline projects | CMP-AGT |
| [`held-out-sh`](held-out-sh/README.md) | the agents on six shell projects kept out of the fifty | CMP-AGT |
| [`nonos-builds-nonos`](nonos-builds-nonos/README.md) | the agents fixing real defects of this tree | CMP-AGT |
| [`agent-stacks`](agent-stacks/README.md) | another agent stack on the fifty projects, with the model and model server the forge uses | CMP-AGT |
| [`proofs`](proofs/README.md), [`proof-targets`](proof-targets/README.md) | the agents proving theorems about extracted code | CMP-FRM |
| [`kernel-latency`](kernel-latency/README.md) | system call and IPC latency and boot to the first user process, against Linux on the same machine; figures in [`results.md`](kernel-latency/results.md) | CMP-KRN |
| [`sel4`](sel4/README.md) | seL4 IPC and hardware figures from sel4bench, booted on the same machine | CMP-KRN, O-K3, O-K4 |
| [`os-latency`](os-latency/README.md) | system call, IPC and context switch latency against Linux | O-K3 to O-K5 |
| [`os-boot`](os-boot/README.md) | boot to the City and memory at the desktop | O-K1, O-K2, O-K6 |
| [`terminal-throughput`](terminal-throughput/README.md) | the terminal emulation core on five fixed workloads | CMP-TRM |
| [`terminal-latency`](terminal-latency/README.md) | key to frame in a booted terminal | CMP-TRM |
| [`terminal-vttest`](terminal-vttest/README.md) | the vttest screens of the terminal against xterm | CMP-TRM |
| [`anon-network`](anon-network/README.md) | bootstrap and fetches of C Tor, Arti and the Nym client; figures in [`results.md`](anon-network/results.md) | CMP-NET |
| [`browser`](browser/README.md) | page load and first paint of Firefox and Chrome on fixed local pages | CMP-BRW |
| [`decoders`](decoders/README.md) | the browser's image and font decoders on fixed inputs, one commit against another on one machine | |
| [`app-start`](app-start/README.md) | GNOME OS pinned and booted, its setup and each application start timed, and the same starts on NONOS ([`nonos.md`](app-start/nonos.md)); figures in [`results.md`](app-start/results.md) | CMP-APP |
| [`soak`](soak/README.md) | a booted image under a repeated load for a set number of hours | SOAK |
| [`hardware`](hardware/README.md) | the real machines that should start NONOS and what does not work on them, from the drivers and the census, each claim cited | hardware matrix |
