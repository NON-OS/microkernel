# The Proofs window

The window is named Proofs in the list of apps and `app.about` in the image. Type `proofs` in the Terminal, or choose `About this system` in the menubar. It opens on the proofs of this boot. Beside them are three more sections: System, This window and Licenses.

The title says in one sentence what this boot proved. Under it, one line names what was checked and held and one names what is not shown, with the reason. The Ø beside it is filled by the share of the steps that are proven: cyan for proven, amber for failed, dark for the rest. On a machine that keeps no rollback floor the part of the rollback check stays dark. Device memory joins the steps only when it is open.

| Title | When |
|---|---|
| `This machine runs a proven kernel and only release programs.` | Every step of the boot that a program can read is proven, every program is in the signed release tree, and a current document of the TPM covers the list of programs. |
| `The kernel is proven and every program is in the release.` | The same without a current document of the TPM. |
| `The kernel is proven. Not every program is in the release.` | A program runs on the signature of its publisher, was let in by a person on this machine, or is a Linux program that was not measured. |
| `The kernel is proven. The programs could not all be checked.` | The list of programs could not be read, is full, or a program in it is only starting or holds more than it was admitted with. |
| `This machine runs on development keys, not a release.` | A development key signed the kernel, and no check failed. The STARK proof may still hold: it is then the one line of the boot in cyan. |
| `The loader says this is proven. Nothing measured the loader.` | The records of the loader say so, and no TPM measured the loader that wrote them. No line has a cyan square then. |
| `This boot is not proven.` | A kernel without a STARK proof or a valid signature that this window can read. |
| `Device memory is open on this machine.` | A device can reach memory it was not given, and nothing else failed. |
| `A check failed on this boot.` | Something was checked and did not hold. The title and the line are amber. |

The word release is used only when a loader the TPM measured says that the keys are the ones published for a release. When it does not say whose keys they are, the first title ends in `only programs it checked`, the second in `every program was checked`, and the third and the lines of the programs say `signed tree`.

Then the boot, a line for each step: Loader, Kernel signature, Rollback, STARK proof, Kernel, Programs. Below it, what is true of this machine now: TPM document, Network route, Device memory, What is kept, Who holds authority.

A filled cyan square means proven in this boot. An empty square means not checked, not covered or only stated, and the word at the end of the line says which. An amber square means a check failed. A line that could not be read never has a cyan square. `Loader says so` and `Development key` name why a line of the boot has none. The chosen line is a full band, amber when what it says failed; its square and its word say the same as before.

| Key | What it does |
|---|---|
| `Up`, `Down`, `Page Up`, `Page Down`, `Home`, `End` | Move through the lines |
| `Tab`, `Shift+Tab` | The next or previous section ([`keys.rs:31`](../../userland/capsule_about/src/about/event/keys.rs#L31 "select_prev_section")) |
| `Enter` or a click | Open a line: what was checked, against which key or root, the whole value, what it does not cover, and how to check it on another machine |
| `Esc` | One page back, and then close |
| `R` | Check again: read the kernel again and ask the TPM to sign a new random challenge |
| `C` | Copy every line, reason and value to the clipboard, to paste into a file. When the copy would name this machine the foot says so first, and a second `C` copies |
| `Q` | Show the measurements and roots of this release as a code for a phone |
| `Tab` | The next section |

Programs opens the list of everything that runs, with the measurement of each and how it was admitted. `In the release` means the kernel measured the program and found it in the signed release tree before it ran; `Enrolled here` means a person let it in on this machine. A program that nobody admitted comes first.

The TPM signs while the window stays usable. A document counts for five minutes and only for the list of programs it was signed over; the window asks for the next one by itself. `Confined` on Device memory names the time of that signature, and without a current document the line says `Not confirmed`.

What it does not tell you:

- `Route checked` is about the default route alone. A program may be set to another one. What a program sends, and who you are to a site you sign in to, are not covered.
- Whether this is the newest release. Rollback shows what the loader compared before it started this kernel: the rollback index of the kernel and the floor the TPM kept at that moment, as `14, floor 13`. That says no newer release had run here, not that none exists. Without a floor the line reads `No floor`, and a floor kept on the disk alone reads `Disk only`.
- A page tells you to compare with the published release only when the keys are those of a release. Otherwise it points at the build of the image.
- The kernel keeps no time for the steps before the first program, so those pages say so and give none.
- No STARK proof covers a program. The kernel checks its place in the release tree, which says which program runs and not that it is free of faults.
- A loader the TPM measured is not shown to be the one that started this kernel.
- The document of the TPM is checked here on the machine that made it. A machine cannot be its own judge: check it from another one with `nsh --connect ADDRESS:PORT --host NAME`.
- The copy holds the key of the TPM, which names this machine for as long as the TPM keeps it. The code holds nothing that names the machine: machines that run the same image show the same code, apart from whether the loader was measured.

System shows the build, what runs now, the devices the kernel counted at boot, the display and what the compositor presents through. This window says how the kernel admitted this window and what the [capability word](../overview/glossary-boot-root-record.md#capability-word) on record for it allows. The admission reads `Verified` only when a proven kernel found the window in the release. Licenses holds the text of the AGPL-3.0-or-later licence and what comes from others.

Back to [The desktop](desktop.md). See also [boot proofs in the glossary](../overview/glossary-amnesic-boot.md).
