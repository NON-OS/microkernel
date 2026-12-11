# Kernel update on QEMU: prepare, update with a new bootloader, the data volume opens

- **Run:** one lane under TCG with a software TPM (swtpm) kept across every boot and an 8 GiB NVMe disk, on the tree with the wrapped key, the one-boot handover and "Update NØNOS (keep my data)". Two development images from that tree: **A** as committed, and **B** with one bootloader caption changed (a new bootloader is a new PCR 4, so the key of A cannot open the volume under B; only the handover can). Every boot ended with no `[LOCK]` line and no trap.
- **Result:**

| Step | What it shows |
|---|---|
| A installed onto the blank disk, first boot from the disk | The block layer chooses the disk (`[BLOCK] NONOS disk on NVMe`). Install NØNOS offers `Prepare this computer for an update`, and P answers `Ready. Restart from the new NØNOS stick and choose Update NØNOS (keep my data).` (`a-prepared.png`). The volume is formatted and opened under the release-approved chain |
| B stick beside the disk: Update NØNOS (keep my data) | The Confirm screen lists what is kept (the data volume, its key, the plan and the table) and what is not (store apps, settings since setup, the wallet vault, Wi-Fi) (`b-confirm.png`) |
| The disk alone under B, first boot | `[DATA] the handover opened the volume; it now opens under this bootloader`, then `[DATA] volume open` |
| The disk alone under B, second boot | `[DATA] volume open`, with no handover line: it opens under the key of B |

- **Key header:** read after each boot, the update wrote nothing to the key header, as `docs/install/update.md` says. The first boot under B opened the volume through the handover record, wrapped the volume key again under the approved key of B and cleared the record; the second boot needed nothing else.
- **Also seen:** under TCG the USB storage of the stick stopped answering during the update and the block layer kept the store of the NVMe disk in its place; the update still went through from the store the loader had read. The kernel now keeps only the disk the loader was read from.
- **Screenshots:** `a-prepared.png`, `b-confirm.png`.
