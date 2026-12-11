# A stale consent erased on a live stick

- **Run:** the development twin of the standard profile, built with test keys, booted as a live stick under QEMU (TCG, `--tpm`, the `iommu=intel`, `usb-kbd` and `usb-tablet` lanes), driven by `tools/nonos_zero_state/steps/consent-{a,b,c}.steps`.
- **Steps:**
  1. **Boot A:** setup in Install mode, which keeps, with "Also software installed here" (`a11-software-allowed.png`). The stick then held the consent token `/nonos/consent/local.token` (32 bytes), the answers, the setup marker and the settings record.
  2. **Between boots:** on a copy of that stick the host erased only the setup marker (`tools/nonos_zero_state/store_rows.py`, `erase`), so the next boot runs setup again with a consent an earlier boot kept.
  3. **Boot B:** setup in Amnesic mode, which keeps nothing, found local software allowed (`b11-software-was-allowed.png`), was set to "Only NONOS software" (`b11-software-only-nonos.png`) and reached the desktop (`b20-desktop.png`). The serial log shows `[ZS] store erase on a boot that keeps nothing` twice, for the payload and for the descriptor.
  4. **Boot C:** setup from the stick boot B left found no token: "Only NONOS software" (`c11-software-found.png`).
- **The stick, read on the host:**

| | Token row | Token sector | Token bytes anywhere on the stick |
|---|---|---|---|
| After boot A | present, 32 bytes | the token | present |
| After boot B | gone | all zero | 0 copies |

  The answers (139 bytes) and the settings record (129 bytes) were left as they were: boot B withdrew only what was revoked.
- **Limits:** one run under TCG on one virtual machine; real hardware is not covered. Boot C has one `ipc.call late policy after 152 ms` line (input_router waits 150 ms) while the policy service was blocked in its own call to vfs, which is separate from the erase.
