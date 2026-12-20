# Roadmap to 0.9.4

NØNOS is an operating system with two jobs in one image.

As an operating system it is a capability microkernel in Rust. Every
program is proved before it runs and holds only what the person grants.
It has its own desktop, terminal, browser, files, settings, editor,
wallet, chat, media, installer and self-update, and its own Tor and Nym
clients, through which every application reaches the internet. Linux
programs run unmodified in a box with no rights. NØNOS applications are
built on the machine and published to the Agora, where they install
through the same 11 gates as Linux packages.

As a machine for AI, one prompt lets local agents write, compile, test and
ship software in any language on a machine the person owns, on the CPU,
with no cloud. Models larger than RAM run through Tide. Work the machine
does can be sold for NOX, and every claim in the sale can be re-checked by
a third party.

The idea joining the two: a running model is a kernel object, the
thought, which the kernel schedules, forks copy-on-write, sleeps to disk,
moves between machines, confines and signs.

## Parts

| Page | Scope |
|---|---|
| [os.md](os.md) | kernel and boot, drivers, file systems, network, desktop applications, Linux applications, the Agora, installer and self-update |
| [thought.md](thought.md) | the running model as a kernel object |
| [runtimes.md](runtimes.md) | every language native on x86_64 and arm64; building on the machine |
| [tide.md](tide.md) | the inference engine and weight streaming |
| [agents.md](agents.md) | agents, sealed tests, the benchmark |
| [city.md](city.md) | the desktop drawn from kernel state; the design system |
| [world.md](world.md) | published listings carried between machines over Nym, with no server |
| [memory.md](memory.md) | recall filtered by the kernel grants |
| [vault.md](vault.md) | continuous history, encrypted backup, pseudonymous publishing |
| [nox-agora.md](nox-agora.md) | bonds, settlement, juries, bounties |
| [nox-access.md](nox-access.md) | what holding NOX gives access to, and the contract behind each |
| [proofs.md](proofs.md) | receipts any third party can check |
| [formal.md](formal.md) | formal verification, property by property |
| [privacy.md](privacy.md) | Tor and Nym, privacy measured |
| [apple.md](apple.md) | native boot on the MacBook Air M5 |
| [mesh.md](mesh.md) | the machines of a person pooled |
| [hardware.md](hardware.md) | the test machines |
| [decentralisation.md](decentralisation.md) | everything working with no server |
| [updates.md](updates.md) | install, two-slot updates, rollback, migration, recovery |
| [accessibility.md](accessibility.md) | localisation and accessibility |
| [bot.md](bot.md) | the bot: pull requests on the repositories of the user |
| [supply-chain.md](supply-chain.md) | pinned dependencies, reproducible builds, SBOM, licences |
| [release-process.md](release-process.md) | building, signing and shipping a release; vulnerabilities |

The release rows and their status are in
[`docs/release/0.9.4-gates.md`](../release/0.9.4-gates.md), and by part in
[`docs/release/0.9.4/`](../release/0.9.4/README.md).

## The bar for 0.9.4

- Every row of the release table passed on one booted image, on main.
- Native on x86_64 laptops and the MacBook Air M5.
- Every product compared on the same machine against the best of its kind,
  with the comparison published (commit, machine, command):
  - the engine against llama.cpp and MLX: tokens per second, time to first
    token, joules per token, on every machine class;
  - agents against the best agent stacks on the 50-prompt benchmark;
  - the kernel against Linux and a formally verified microkernel: system call and IPC latency, boot
    time, memory footprint; the formal scoreboard against the
    properties verified kernels prove;
  - the browser against Firefox and Chromium, the terminal against the
    fastest terminals, every application against what macOS, Windows and
    GNOME ship;
  - the Tor and Nym clients against Arti, C Tor and the Nym client itself.
- The desktop at 60 frames per second at 1080p and 4K; first boot to a
  working desktop in under two minutes; no crash in a 24-hour soak.
- Drivers at the device rated speed on real hardware.
- No packet out without a yes over 24 hours idle.

## Order of work

| Phase | Exit |
|---|---|
| 0 | main boots to the desktop; the three selftest lanes pass; no open high-severity finding |
| 1 | every built row has run its gate, passed or failing |
| 2 | each new mechanism passes on real hardware |
| 3 | every remaining row passed; every application measured against the best of its kind |
| 4 | one image passes every row in a recorded run |

## Evidence

A row passes only on a booted image built from a commit on main, with the
sha256 of the image, the command, the machine and the log. Rows that show a
screen carry screenshots at 1080p and 4K, or photographs on the M5.
