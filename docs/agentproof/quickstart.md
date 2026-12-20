# AgentProof quickstart: run an agent in a box and read what it tried

AgentProof runs a program you do not fully trust (an AI agent, or code an AI wrote) as an
ordinary Linux program in a box NONOS enforces. When it ends you get a report of everything
the box refused, by kind, with examples.

Everything in this quickstart was run on a booted NONOS 0.9.3 development image: QEMU, Intel IOMMU
enforcing, the Terminal opened from the dock of that build. No image now builds the dock ([`userland/capsule_desktop_shell/Capsule.mk:33-40`](../../userland/capsule_desktop_shell/Capsule.mk#L33-L40 "desktop-dock")): the Terminal opens at login, and `Ctrl+Alt+T` brings it back. The outputs in its steps are copied from that boot.

## Parts

- [1 to 3: write the agent, run it in a box, choose the box](quickstart-run.md)
- [4 and 5: keep the box as a file, and run it from automation](quickstart-file.md)
- [6 and 7: give the agent a destination, and learn the box](quickstart-network.md)

## What this does and does not prove

- The report is what `capsule_linux` refused, sent on frames keyed by the Terminal; a program
  cannot print, hide or change its own report.
- It is not yet a signed receipt. The kernel sealed record of the run, a TPM quote and an
  offline verifier are not on main yet; until they are, nothing in this quickstart is signed.
- The counts are `capsule_linux` enforcement, not the sealed histogram of the kernel.

## See also

- [Run a program in a box](../using/linux-box.md)
- [The policy file format](policy-format.md)
- [The Gauntlet: run an agent in a box on every change](gauntlet.md)
- [Linux programs](../using/linux-programs.md)
