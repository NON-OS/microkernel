# Runs on the M5

What only the MacBook Air M5 itself can show, in the order to run it. Each
names the page that holds its steps and what is filed from it. Everything
else in [the support matrix](support.md) is held off the target or under
QEMU.

| Run | Row | Page | What is filed |
|---|---|---|---|
| The first stage on the panel | A1 | [a1-stage1-on-the-panel.md](a1-stage1-on-the-panel.md), through [install.md](install.md) | The photograph, the commit and the SHA-256 of `boot.bin`, `sw_vers`, the System Firmware Version, the date |
| macOS left intact | A-16 | [macos-intact.md](macos-intact.md) | `bputil -d` before the install, and `bootpolicy-after.txt` after |
| The SMC probe boot | A-PWR | [m5-map.md](m5-map.md), A-PWR | the line of the probe with the shared buffer address of the SMC, which places power off; the image is built from main when the run is set |
| Decode and prompt beside llama.cpp | A-11 | [m5-decode.md](m5-decode.md), steps 1 to 4 | The text of each step, `sw_vers`, the commit |
| SME against dot, bit for bit | A-11 | [m5-decode.md](m5-decode.md), step 5 | `tide-sme-check` output; a pass lets the engine rank SME by its measured speed |
