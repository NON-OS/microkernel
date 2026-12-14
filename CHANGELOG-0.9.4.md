# NØNOS 0.9.4

The release where NØNOS becomes a machine for AI. Next to the microkernel and
its boxes, 0.9.4 adds Tide, an inference engine that runs models on the CPU
and streams those larger than memory; agents that build software against
sealed tests; the City, a desktop drawn from the event log; the Memory and the
Mesh; the NOX contracts behind the Agora; and native ports of twenty
languages. The full account, area by area and with a cite for every line, is
in [docs/release/0.9.4-what-is-new/](docs/release/0.9.4-what-is-new/README.md).

0.9.4 has not shipped. It ships when every row of
[the release gates](docs/release/0.9.4-gates.md) has passed on one booted
image; 2 of 323 rows have passed. Unless a line says otherwise, the runs
behind these changes are development images under QEMU or KVM, or host tests.

| Since 0.9.3.5 | 0.9.3.5 | main |
|---|---|---|
| Capability bits (`abi/caps.toml`) | 44 | 52 |
| Native system calls (`abi/syscalls.toml`) | 196 | 230 |
| Capsules (`Capsule.mk`) | 155 | 190 |
| Crates (`Cargo.toml`) | 1,074 | 1,652 |
| Linux calls served, of 373 | 226 | 256, and none left unserved |

Counted on 2026-12-14 between 5e48785fb1, the last main commit before the
0.9.3.5 seal, and ff0dc60c51: 6,581 commits, merges left out.

## Added

- **Tide.** GGUF models of the Qwen2, Qwen3, Llama and DeepSeek-V2/V3
  families on nine kernel classes, scalar to AMX, NEON, SME and wasm, each
  giving the same bits; waves that read the next layer while one computes;
  drafting, copy drafts and memoisation; a receipt any second machine can
  replay. Decode at 1.12x to 1.55x llama.cpp on four x86 classes in a KVM
  guest. [Tide](docs/release/0.9.4-what-is-new/tide.md)
- **Agents.** `forge` turns a goal and approved acceptance tests into a
  project: planner, coder, tester and reviewer in boxes, a merge only on green
  and approval, and a flight recorder whose log is sealed every 256 records.
  [Agents](docs/release/0.9.4-what-is-new/agents.md)
- **The City.** A desktop folded from the event log, with rewind, fork and
  replay, the process table and the City agreeing frame by frame, and visits
  to the Agora over Nym. [The City](docs/release/0.9.4-what-is-new/the-city.md)
- **Memory and the Mesh.** Records sealed one key each and recalled only under
  a grant; two machines paired by an eight-digit code over an X-Wing exchange,
  post-quantum. [Memory and the Mesh](docs/release/0.9.4-what-is-new/memory-and-mesh.md)
- **NOX and the Agora.** Thirteen Vyper contracts for machine bonds, work
  settlement, juries, releases, bounties and escrow, with signed reviews,
  receipt chains and the install gate on the OS side. Not deployed.
  [NOX and the Agora](docs/release/0.9.4-what-is-new/nox-and-the-agora.md)
- **Wallet and Node.js.** The wallet of the depth 26 shielded pool, reading
  through two hosts; Node.js 26.15.0 on the NØNOS C library.
  [Nodes and wallets](docs/release/0.9.4-what-is-new/nodes-and-wallets.md)
- **Runtimes.** The NØNOS C library, C++, Go, Python, JavaScript, WebAssembly,
  Zig, Java, Ruby and eleven more as native ports, most with a test capsule
  that carries the upstream suite to a booted image; rustc with cargo and
  clang with lld cross-built.
  [Runtimes](docs/release/0.9.4-what-is-new/runtimes-and-compilers.md),
  [by language](docs/release/0.9.4-what-is-new/runtimes-by-language.md)
- **Linux personality.** Every x86-64 Linux call is served or refused by name;
  arm64 guests; a network grant the kernel decides; programs proved from the
  packages drive. [Linux personality](docs/release/0.9.4-what-is-new/linux-personality.md)
- **Kernel.** A capability object core with per-process tables of 4,095
  slots, copy, mint, move, delete and revoke, endpoints and notifications;
  eight new capability bits; process spawn, jobs and thread redirect.
  [Kernel and boot](docs/release/0.9.4-what-is-new/kernel-and-boot.md)
- **aarch64 and Apple silicon.** The aarch64 kernel boots under QEMU to userspace and its
  capsules, and through the NØNOS first stage for Apple silicon under QEMU; SME and NEON
  kernels in Tide. [Hardware and drivers](docs/release/0.9.4-what-is-new/hardware-and-drivers.md)
- **Hardware.** DMA granted in whole units, a posture for machines with no
  IOMMU, raw network capture under its own bits, and the Apple M5 drivers,
  held so far under QEMU alone. [Hardware and drivers](docs/release/0.9.4-what-is-new/hardware-and-drivers.md)
- **Network and privacy.** The route chosen per app, Direct only on
  development builds, a ledger of what was sent since boot, Tor stream
  isolation per process. [Network and privacy](docs/release/0.9.4-what-is-new/network-and-privacy.md)
- **Desktop and developer tools.** The Launchpad, text size to 200%, `nonos
  dev` to build and publish an app on the machine, git with credentials the
  keyring holds. [Desktop](docs/release/0.9.4-what-is-new/desktop-and-apps.md),
  [developer tools](docs/release/0.9.4-what-is-new/developer-tools.md)
- **Proofs.** Kernel modules extracted to Lean whole, the capability core
  refined to its specification with integrity, confinement and
  noninterference, and 391 headline theorems each with its assumptions.
  [Formal and proofs](docs/release/0.9.4-what-is-new/formal-and-proofs.md)

## Changed

- Each capsule is enrolled at its own slot of a Poseidon tree and admitted by folding its path
  to the root: 170 capsules enrol in 0.11 s on four cores, where proving each slot took 101 s,
  and all 170 verify in 0.06 s. The kernel and the loader keep their STARK proofs.
- `MkMmap` maps up to 2,560 MiB, up from 1 GiB.
- A desktop with a passphrase starts locked.
- The build, the gates and the release seal: [security, build and release](docs/release/0.9.4-what-is-new/security-build-release.md).

## Removed

- The snake game capsule.

## Known gaps

- 321 of 323 release rows have not passed; each part lists its own in
  [`docs/release/0.9.4/`](docs/release/0.9.4/README.md).
- No run from the MacBook Air M5 itself is filed in the tree yet; the runs and what each
  must show are in [m5-runs.md](docs/apple/m5-runs.md).
- No Agora contract is deployed.
- The City is a development capsule that no release image carries.
