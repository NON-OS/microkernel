# Standard image inventory (generated at 551bbd3470)

Profile `standard` = kernel features `microkernel-full-gui` + `nonos-server`, minus `capsule-serial-debug` (tools/nix/config.nix). 109 components: the kernel, the loader and 107 capsules. LOC counts non-blank, non-comment Rust lines in the crate of the component itself. "unsafe" counts `unsafe {`, `unsafe fn`, `unsafe impl`, `unsafe extern` sites. "no SAFETY" is a heuristic upper bound: the number of sites with no SAFETY/Safety comment in the 6 lines above them, so a file-level anchor is not seen. Caps are the manifest ceiling from tools/nix/capsules.json; "unproven" lists the bits scripts/cap_audit.py finds no evidence for (status `no evidence`). C code is not in the LOC column: see the note below.

C compiled into the standard image: `userland/nonos_qjs/vendor` (QuickJS-ng 0.15.1, quickjs.c 64,129 lines, libregexp 3,474, libunicode 2,069, dtoa 1,619; plus 2,426 lines of hand-written DOM bindings, eval shim and stubs), linked into `browser`; `third_party/minimp3` linked into `audio_player`. PQClean C is used by host tools and proofs.

Unique totals over the 109 components and their 208 in-tree crate directories: about 766,600 Rust LOC, 3,606 unsafe sites (2,061 in the kernel `src/`, 877 on the driver side), 1,231 of them with no SAFETY comment in the 6 lines above (heuristic, upper bound). The per-site list was produced with the inventory script and is kept with the audit notes, not in the tree.

Base 551bbd3470 is the commit of 9 November 2026. One component it lists has
since left the tree: `capsule_snake`, removed on 29 November 2026 (da5b428987).
Every other directory the parts name exists on 2026-12-20.

## Parts

- [The kernel, the loader and the capsules that are not drivers](inventory-standard-capsules.md)
- [The driver capsules](inventory-standard-drivers.md)
- [Not OS functionality, and evidence that points at nothing](inventory-standard-findings.md)
