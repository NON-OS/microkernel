# Media of the documentation

The figures and screenshots the READMEs and pages of NONOS show.

| Files | What they are | Source |
|---|---|---|
| `diagram-*.svg` (30) | system figures: layers, boot chain, capability check, IPC, IOMMU domains, network routes and others | the `diagram-formal-*` figures are written by `formal/scripts/diagrams.py`; the others have no script in the tree yet |
| `*.jpg` (18) | screenshots of setup, the desktop, the marketplace, refusals, settings and the wallet | booted images, as listed by the pages that show them |
| `shots/` (14) | boot and desktop frames of one development image, Section A: the loader, all eight boot menu entries, the attestation card, the desktop | [shots/README.md](shots/README.md): commit, image hash, QEMU command and the hash of each file |

A `diagram-formal-*` SVG is rebuilt by its script.
