<div align="center">

<h1>NØNOS</h1>

**The private operating system for AI.**

On hardware the person owns. A capability microkernel in Rust, post-quantum signatures, Nym by default and Tor the alternative, nothing kept unless the person installs.

<a href="docs/release/0.9.4-gates.md"><img src="assets/badges/release.svg" alt="release: 0.9.4 pre-release"></a> <a href="LICENSE"><img src="assets/badges/license.svg" alt="license: AGPL-3.0"></a> <a href="src"><img src="assets/badges/kernel.svg" alt="kernel: Rust"></a> <a href="docs/release/0.9.4/formal.md"><img src="assets/badges/proofs.svg" alt="Lean 4: 0 sorry"></a> <a href="src/security/nonos_id_cert/policy.rs#L28-L29"><img src="assets/badges/signatures.svg" alt="signatures: ML-DSA-65 + Ed25519"></a>

<img src="docs/media/hero.jpg" width="100%" alt="The NØNOS desktop, and Files, Editor, Terminal and Processes, from a booted development image">

[Documentation](docs/README.md) · [Install](docs/README-user.md) · [What is new in 0.9.4](docs/release/0.9.4-what-is-new/README.md) ·
[Security model](docs/README-security-reviewer.md) · [Screenshots](docs/media/shots/README.md)

</div>

<table><tr><td width="33%"><b>Private by default</b><br>Nothing is kept unless the person installs. Nym by default, Tor the alternative, and no silent fallback to a direct route.</td><td width="33%"><b>Least authority</b><br>A capability microkernel: a call without its capability gets EPERM, or SIGSYS outside the manifest, and the spawn gate checks each capsule before it runs.</td><td width="33%"><b>AI on the machine</b><br>Models run on the CPU through Tide. Agents build software against tests sealed before any code exists.</td></tr></table>

> [!IMPORTANT]
> **0.9.4 is not yet released.** It ships when all 323 [release gates](docs/release/0.9.4-gates.md) pass
> on one booted image; 3 have passed. No Agora contract is deployed, and nothing here has had an
> external audit. Nothing in 0.9.4 reads booted until its run is recorded on main; where each area
> stands is in [release readiness](docs/release/0.9.4/release-readiness.md).

## At a glance

| | Figure | Source |
|---|---:|---|
| Capability bits, each checked on every NØNOS system call | **52** | [`abi/caps.toml`](abi/caps.toml) |
| Native system calls, 41 more than 0.9.3.5 | **237** | [`abi/syscalls.toml`](abi/syscalls.toml) |
| Capsules in the tree: drivers, services, apps and test suites, each in its own box | **197** | `Capsule.mk` files on main |
| Linux calls served, of 373; the rest refused by name, none unserved | **256** | [Linux personality](docs/release/0.9.4-what-is-new/linux-personality.md) |
| Languages ported to the NØNOS C library or Rust std | **20** | [Runtimes](docs/release/0.9.4-what-is-new/runtimes-and-compilers.md) |
| Enrolment of 170 capsules into slot-bound trees, 4 cores | **0.11 s**, was 101 s | [Formal and proofs](docs/release/0.9.4-what-is-new/formal-and-proofs.md) |
| Lean 4 theorems in `verification/lean`, in the proof corpus root, no `sorry` | **1,586** | [Formal, F-2](docs/release/0.9.4/formal.md) |
| Kani harnesses in `userland`, each a bounded model check | **122** | [Formal](docs/release/0.9.4/formal.md) |
| Runnable proof crates under `userland`, each its own cargo test suite | **284** | [`tools/nix/checks.nix`](tools/nix/checks.nix) |
| Tide decode against llama.cpp, four x86 classes, KVM guest | **1.12x to 1.55x** | [Measured](docs/userland/tide/measured.md) |

## The system

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart TB
    hw["x86-64 · aarch64 · Apple M5<br/>TPM 2.0 · IOMMU"] --> ld["NØNOS loader<br/>signature and STARK proof of the kernel"]
    ld --> k["microkernel, ring 0<br/>capabilities · IPC · scheduler · spawn gate · ZeroState wipe"]
    k --> drv["driver capsules<br/>DMA confined by the IOMMU"]
    k --> net["network stack<br/>Nym by default, Tor, no silent fallback"]
    k --> rt["native runtimes<br/>C · C++ · Rust · Go · Python · JS · WASM · Zig · Java · ..."]
    k --> lnx["Linux personality<br/>unmodified x86-64 and arm64 programs"]
    k --> tide["Tide<br/>CPU inference, models larger than RAM"]
    tide --> ag["agents<br/>sealed tests, receipts"]
    ag --> city["the City<br/>desktop folded from the event log, development"]
    k --> wal["wallet and keyring<br/>signing inside the keyring"]
    wal --> net --> nox["NOX contracts on Ethereum<br/>bonds · settlement · juries"]
```

| Area | What holds on main | Code |
|---|---|---|
| Isolation | A call without its capability gets EPERM; a native capsule that calls outside its manifest is ended with SIGSYS; a grant never leaves the manifest envelope | [dispatch](src/syscall/contract/dispatch.rs#L35 "dispatch") · [verdict](src/syscall/contract/deny/verdict.rs#L44 "verdict") · [envelope](src/syscall/microkernel/capability/grant_rule.rs#L48 "within_envelope") |
| Post-quantum trust | A release capsule certificate needs Ed25519 and ML-DSA-65 both. A release loader runs only a kernel whose STARK proof verifies, with no trusted setup. Each capsule is enrolled at a slot of a Poseidon tree, and the spawn gate rebuilds its leaf from the ELF and the rights it is about to grant and folds it to the root | [policy](src/security/nonos_id_cert/policy.rs#L28-L29 "NONOS_PRODUCTION_POLICY") · [loader](nonos-boot-measure/src/gate/membership.rs#L69 "ProofRequired") · [spawn gate](src/security/capsule_attest/path.rs#L73 "verify_v5") |
| Amnesia | Nothing is kept unless the person installs. An orderly shutdown wipes device buffers, process memory, stacks, caches, the key vault and the heap; a panic wipes the heap alone | [`src/security/hardening/memory_sanitization/shutdown_wipe.rs:31`](src/security/hardening/memory_sanitization/shutdown_wipe.rs#L31 "zerostate_shutdown_wipe") |
| Privacy network | Nym by default, Tor the alternative, Direct on development builds only. No route when the chosen network is down; the wallet never goes direct | [pick](userland/nonos_route_link/src/pick.rs#L115 "pick") · [wallet](userland/nonos_route_link/src/pick.rs#L83 "private_only") |
| Linux programs | Run in a process with no NØNOS capability; one that holds a model gets EACCES on any internet socket | [offline](userland/capsule_linux/src/linux/net/offline.rs#L40-L43 "refuse_inet") |
| Agents | Acceptance tests are sealed before any code exists, and no task may write inside one | [sealed](userland/agent_graph/src/rules/write.rs#L51 "under_any") |

## Proved in Lean 4

Five headline properties hold over every reachable state of the kernel model, for every platform.
The first, as it stands in [`formal/Formal/Headline.lean`](formal/Formal/Headline.lean#L33-L38 "capability_monotonicity"):

```lean
theorem capability_monotonicity {P : Platform} {s : State} (hr : Reachable P .targetEnvelope s)
    {p : Pid} {c : Capsule} (hc : s.caps p = some c) :
    Within c.held (declared P c.request) ∧
    Within c.held c.request.cert.ceiling ∧
    Within c.held P.imageCeiling ∧
    Within c.held c.envelope := by
```

Beside it: admission soundness, syscall-gate completeness, noninterference over the refined
capability core, and the NOX fee split proved to sum to the fee to the wei. The extraction tier
lowers 485 kernel files to Lean and states for each function that it never fails; 18 bodies that
Aeneas cannot translate stay trusted, listed and ratcheted. [Formal and
proofs](docs/release/0.9.4-what-is-new/formal-and-proofs.md) gives every tier and what each theorem
assumes.

## Tide

Every waiting session advances on one shared read of the weights, a wave; every CPU class gives the same bits, so any answer replays.

```mermaid
%%{init: {'theme':'neutral', 'themeVariables': {'xyChart': {'plotColorPalette': '#555555'}}}}%%
xychart-beta
    title "Tide decode speed, llama.cpp = 1.0"
    x-axis ["AVX2", "AVX-512", "AVX-512 VNNI", "AMX"]
    y-axis "times llama.cpp" 0 --> 1.6
    bar [1.12, 1.30, 1.37, 1.55]
```

Qwen2.5-Coder 1.5B Q4_K_M, 4 threads, host runs in one KVM guest, model held in memory ([measured.md](docs/userland/tide/measured.md)).
A model larger than memory, streamed, decodes at 0.84x; the Arm classes are not yet measured.

## Build on NØNOS, earn NOX

An app, skill pack or model pack is listed from a machine with a NOX bond. A buyer pays once in NOX;
the seller is credited the price less a 10% fee fixed in code, of which 50% goes to bonded machines
for verified work, 20% to creators by verified install and 30% to the team
([`fee_split.vy`](nox/vyper/src/fee_split.vy#L37-L39 "parts")). The paid install has not yet run end
to end on a booted image, and the contracts run on a mainnet fork only ([NOX and the
Agora](docs/release/0.9.4-what-is-new/nox-and-the-agora.md)).

## Platforms

x86-64 is the release target. The aarch64 kernel, 739 files of its own, boots under QEMU to
userspace and its capsules, and through the NØNOS first stage for Apple silicon under QEMU. The runs
on the MacBook Air M5 itself are in [m5-runs.md](docs/apple/m5-runs.md), and the status of every
Apple row in [m5.md](docs/release/0.9.4/m5.md).

## Build, read, contribute

`make image` builds the desktop, or the image `make menu` chose; `make run` starts it under QEMU;
`make test` runs every proof crate and static check; `make help` lists the other words. Nix with flakes is the only
requirement, the build is offline from pinned inputs, and no build holds a key ([Build
NØNOS](docs/build/README.md)). Changes start at [CONTRIBUTING.md](CONTRIBUTING.md); flaws go through
[SECURITY.md](SECURITY.md). NØNOS is AGPL-3.0-or-later.
