# What is new in 0.9.4

This is the full account of what changed between 0.9.3.5 and 0.9.4, one page
per area. Each page says what the area is, lists what is new with the line of
code that holds it, gives the status of its release rows, and ends with the
commands to check it. The short form is [CHANGELOG-0.9.4.md](../../../CHANGELOG-0.9.4.md);
the rows themselves are in [the release gates](../0.9.4-gates.md).

The base is 5e48785fb1, the last main commit before the 0.9.3.5 seal. Each
commit since it is given an area by
[`tools/release_notes`](../../../tools/release_notes/README.md):
`python3 tools/release_notes/notes.py 5e48785fb1 origin/main --check` lists
each commit with no area and fails while one is left. On main at 252f7fc6c8,
read with the whole history, it lists 1507; the release procedure needs 0.

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    os["the operating system<br/>kernel · hardware · Linux · runtimes · network · desktop"]:::ring0
    ai["the machine for AI<br/>Tide · agents · Memory · Mesh · the City"]:::ring3
    econ["the economy<br/>NOX · the Agora · wallets"]:::trusted
    proof["the evidence<br/>proofs · gates · release"]:::trusted
    os --> ai --> econ
    proof -.-> os
    proof -.-> ai
    proof -.-> econ
    classDef ring0 fill:#e8eef8,stroke:#4a6fa5,color:#1f2328
    classDef ring3 fill:#eef5ea,stroke:#4f7f3a,color:#1f2328
    classDef trusted fill:#f1ecf8,stroke:#6a4fa5,color:#1f2328
```

## The operating system

| Page | What it covers |
|---|---|
| [Kernel and boot](kernel-and-boot.md) | the capability object core, 34 new system calls, eight new capability bits, the TPM rollback floor, capsule admission |
| [Hardware and drivers](hardware-and-drivers.md) | the broker, DMA in whole units, machines with no IOMMU, the Apple M5 drivers |
| [Linux personality](linux-personality.md) | every Linux call served or refused by name, arm64 guests, the network grant, the packages drive |
| [Runtimes and compilers](runtimes-and-compilers.md) | the C library, every language port, its test capsule and its row |
| [Runtimes by language](runtimes-by-language.md) | what each language brings, one section each |
| [Network and privacy](network-and-privacy.md) | the route per app, the sent ledger, Tor stream isolation, the Nym inbox |
| [Desktop and applications](desktop-and-apps.md) | the shell, the compositor, the browser, Settings, the Terminal, the wallet window |
| [Developer tools](developer-tools.md) | `nonos dev`, git, the packages drive, the development image |

## The machine for AI

| Page | What it covers |
|---|---|
| [Tide](tide.md) | the inference engine, its kernels, waves, drafting, receipts and figures against llama.cpp |
| [Agents](agents.md) | the forge, sealed tests, the flight recorder, the thought |
| [Memory and the Mesh](memory-and-mesh.md) | records sealed one key each, granted recall, pairing two machines |
| [The City](the-city.md) | the desktop folded from the event log, rewind, fork and replay |

## The economy

| Page | What it covers |
|---|---|
| [NOX and the Agora](nox-and-the-agora.md) | the Vyper contracts, reviews, receipts, the install gate |
| [Nodes and wallets](nodes-and-wallets.md) | the Node.js port, the shielded pool wallet, the keyring |

## The evidence

| Page | What it covers |
|---|---|
| [Formal and proofs](formal-and-proofs.md) | extraction to Lean, the capability core refinement, 433 theorems, STARK attestation |
| [Security, build and release](security-build-release.md) | the attack suite, CI gates, supply chain, reproducible builds, the seal |
