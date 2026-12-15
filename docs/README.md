# NØNOS documentation

NØNOS is a private operating system for running AI on hardware the person owns. A capability
microkernel in Rust runs alone in ring 0; every driver, service, application and Linux program
runs in ring 3 as a capsule that holds only the rights its signed manifest grants. Models run on
the CPU through Tide, agents build software against sealed tests, the City draws the machine from
its own records, and the Agora lets builders sell their work for NOX. Each page states what the
code on `main` does and cites the file and line; where a page and the code disagree, the code is
what runs.

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    os["The operating system<br/>kernel · drivers · Linux · runtimes · network"]:::ring0
    ai["The machine for AI<br/>Tide · agents · Memory · Mesh · the City"]:::ring3
    econ["The economy<br/>NOX · the Agora · the wallet"]:::trusted
    proof["The evidence<br/>Lean proofs · STARK attestation · release gates"]:::trusted
    os -->|"capsules and capabilities"| ai
    ai -->|"work that can be sold"| econ
    proof -.->|"checks"| os
    proof -.->|"checks"| ai
    proof -.->|"checks"| econ
    classDef ring0 fill:#e8eef8,stroke:#4a6fa5,color:#1f2328
    classDef ring3 fill:#eef5ea,stroke:#4f7f3a,color:#1f2328
    classDef trusted fill:#f1ecf8,stroke:#6a4fa5,color:#1f2328
```

## Start here, by what you want to do

| You want to | Start at |
|---|---|
| boot from a stick, set up, install and use the desktop | [User guide](README-user.md) |
| write a program, sign it and ship it as a capsule | [Capsule developer](README-capsule-developer.md) |
| write, compile and run code in any language on NØNOS | [Languages and runtimes](userland/runtimes/README.md) |
| run models and agents on the CPU | [Tide](userland/tide/README.md) · [Agents](userland/agents/README.md) |
| build something and sell it for NOX | [The Agora](userland/agora/README.md) |
| make a device work through the broker | [Driver developer](README-driver-developer.md) |
| change the kernel | [Kernel developer](README-kernel-developer.md) |
| find any directory, module or crate in the tree | [Code map](code-map/README.md) |
| check every claim, and where the claims stop | [Security reviewer](README-security-reviewer.md) |
| put a Linux program in the Marketplace | [Packager](README-packager.md) |

## The operating system

| Part | Door |
|---|---|
| What NØNOS is, its threat model, installing it | [What NØNOS is](README-what-nonos-is.md) · [Threat model](overview/threat-model.md) |
| The microkernel: memory, capabilities, IPC, scheduling, spawn | [The kernel](README-kernel.md) |
| Drivers and the hardware broker | [Drivers](README-drivers.md) |
| Capsules, manifests, the Linux personality, services | [Userland](README-userland.md) |
| x86-64, aarch64, riscv64 and the Apple M5 | [Architectures](README-architectures.md) · [Apple silicon](apple/README.md) |
| Nym, Tor, the route each app takes | [Privacy network](using/privacy-network.md) · [Privacy guarantees](security/privacy-guarantees.md) |
| The desktop and every app | [Using NØNOS](README-using-nonos.md) |

## The machine for AI

| Part | Door |
|---|---|
| Tide: GGUF models on the CPU, waves, receipts, figures against llama.cpp | [Tide](userland/tide/README.md) |
| Agents: goals, sealed tests, the flight recorder | [Agents](userland/agents/README.md) |
| The City: the desktop folded from the event log | [The City](userland/city/README.md) |
| Memory and the Vault: records sealed to this machine, recall by word, amnesic sessions | [Memory](userland/memory/README.md) |
| A local model in the Terminal | [Local model](using/local-ai.md) |

## The economy

| Part | Door |
|---|---|
| Build, list, earn: bonds, settlement, juries, bounties | [The Agora](userland/agora/README.md) |
| Each OS feature and the contract that serves it | [OS features and their contracts](nox/os-features.md) |
| The wallet and the keyring | [Wallet](using/wallet.md) |

## The evidence

| Part | Door |
|---|---|
| Lean 4 models, the extraction tier and every theorem with its assumptions | [Formal](../formal/README.md) |
| STARK attestation of the kernel and the loader, capsule enrolment | [Boot chain and signatures](security/boot-chain-and-signatures.md) |
| Where every guarantee stops | [Security](security/README.md) |

## Release 0.9.4

What changed since 0.9.3.5, area by area: [What is new in 0.9.4](release/0.9.4-what-is-new/README.md),
and in one page, [CHANGELOG-0.9.4.md](../CHANGELOG-0.9.4.md). The release rows, each with its gate
and status: [release/0.9.4/README.md](release/0.9.4/README.md); the rules a row must meet before it
counts as passed: [release/0.9.4-gates.md](release/0.9.4-gates.md).
