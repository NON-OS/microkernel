# 0.9.4 release rows, by part

The rows of the 0.9.4 release, one per item, each with the gate that passes
it and the area that builds it. The status rules and the evidence format are
those of [0.9.4-gates.md](../0.9.4-gates.md): a row is passed only when its
gate ran on a booted image from main, with the commit, the image sha256,
the command, the machine and the log, and for a screen, booted screenshots at
1080p and 4K (the Apple M5 panel by photograph).

Where a row already exists in [0.9.4-gates.md](../0.9.4-gates.md) or in a
roadmap page, the row here names it and does not repeat it. A few rows carry
a status outside the four of that page: partial, in progress, contracts
built, and written and reviewed. None of them is passed.

| Page | Part | Rows |
|---|---|---|
| [os.md](os.md) | The operating system: kernel and boot, drivers, storage, network | 48 |
| [os-apps.md](os-apps.md) | Desktop applications, Linux applications, runtimes, installer and updates, localisation, power | 61 |
| [ai.md](ai.md) | The AI computer: engine, the thought, agents, Memory, the Mesh | 52 |
| [ai-records.md](ai-records.md) | The AI records against llama.cpp, and their evidence format | 5 |
| [bot.md](bot.md) | The NØNOS bot and self-improvement | 26 |
| [m5.md](m5.md) | NØNOS native on the Apple M5 | 17 |
| [formal.md](formal.md) | Formal verification | 22 |
| [privacy.md](privacy.md) | Privacy, decentralisation, NOX and the Agora | 33 |
| [security.md](security.md) | Security, supply chain, release | 25 |
| [proofs.md](proofs.md) | Proofs: the pin, its verifiers, red team, costs, the seal | 6 |
| [design.md](design.md) | Design | 8 |
| [public.md](public.md) | Website, public source, documentation, films | 20 |

The carrier board is outside 0.9.4.

The steps from a green main to the publish, each with its command or who
does it, are in [the release checklist](release-checklist.md), and what a
rehearsal of the seal found is in [the rehearsal of the seal](release-rehearsal.md).
Every row still waiting for a booted run is in
[what still needs a booted run](booted-run-list.md).
What the browser, the name service and Wi-Fi send and keep, each line with
its test, is in [what NØNOS sends and stores](privacy-sends-and-stores.md).
Where each area stands, built, host-tested, booted and its known limits,
is in [release readiness](release-readiness.md).

Areas: **kernel** (kernel core, capabilities, IPC, the thought, boot chain,
formal), **engine** (Tide, CPU kernels, agents, the Mesh, the agent loop of the
bot), **desktop** (the City, design system, applications, browser, Tor and
Nym, localisation, the Agora and NOX, the bot GitHub client), **platform**
(runtimes, Linux layer, terminal, editor, storage, drivers, power,
installer, updates), **apple** (the native M5), **release** (the release
table, security review, privacy and decentralisation gates, supply chain,
release process).

## Check it yourself

```
grep -E '^\| [A-Z][A-Za-z0-9.-]* \|' docs/release/0.9.4/os.md | grep -vc '^| Row |'   # 48
```
