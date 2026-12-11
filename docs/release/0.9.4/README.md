# 0.9.4 release rows, by part

The rows of the 0.9.4 release, one per item, each with the gate that passes
it and the area that builds it. The status rules and the evidence format are
those of [0.9.4-gates.md](../0.9.4-gates.md): a row is passed only when its
gate ran on a booted image from main, with the commit, the image sha256,
the command, the machine and the log, and for a screen, booted screenshots at
1080p and 4K (the Apple M5 panel by photograph).

Where a row already exists in [0.9.4-gates.md](../0.9.4-gates.md) or in a
roadmap page, the row here names it and does not repeat it.

| Page | Part | Rows |
|---|---|---|
| [os.md](os.md) | The operating system: kernel and boot, drivers, storage, network | 44 |
| [os-apps.md](os-apps.md) | Desktop applications, Linux applications, runtimes, installer and updates, localisation, power | 61 |
| [ai.md](ai.md) | The AI computer: engine, records, the thought, agents, Memory, the Mesh | 46 |
| [bot.md](bot.md) | The NØNOS bot and self-improvement | 26 |
| [m5.md](m5.md) | NØNOS native on the Apple M5 | 16 |
| [formal.md](formal.md) | Formal verification | 22 |
| [privacy.md](privacy.md) | Privacy, decentralisation, NOX and the Agora | 31 |
| [security.md](security.md) | Security, supply chain, release | 21 |
| [proofs.md](proofs.md) | Proofs: the pin, its verifiers, red team, costs, the seal | 6 |
| [design.md](design.md) | Design | 8 |
| [public.md](public.md) | Website, public source, documentation, films | 20 |

The carrier board is outside 0.9.4.

Areas: **kernel** (kernel core, capabilities, IPC, the thought, boot chain,
formal), **engine** (Tide, CPU kernels, agents, the Mesh, the agent of the bot
loop), **desktop** (the City, design system, applications, browser, Tor and
Nym, localisation, the Agora and NOX, the bot GitHub client), **platform**
(runtimes, Linux layer, terminal, editor, storage, drivers, power,
installer, updates), **apple** (the native M5), **release** (the release
table, security review, privacy and decentralisation gates, supply chain,
release process).
