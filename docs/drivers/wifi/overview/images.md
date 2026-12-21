# Which images carry them

The full image, the one `make` builds, adds both Wi-Fi drivers to the desktop (`Cargo.toml:627-638`, `microkernel-full-gui`). The `qemu` [build profile](../../../overview/glossary-boot-root-record.md#build-profile), `make PROFILE=qemu`, builds the desktop without them ([`tools/nix/config.nix:50-54`](../../../../tools/nix/config.nix#L50-L54 "networkFeatures"), `qemu`), and the air-gapped profile drops every network driver ([`tools/nix/config.nix:50-57`](../../../../tools/nix/config.nix#L50-L57 "networkFeatures"), `networkFeatures`). The hardened profile keeps them but drops the [serial console](../../../overview/glossary-rollback-index.md#serial-console) for capsules, so neither driver writes a log line there ([`tools/nix/config.nix:76-83`](../../../../tools/nix/config.nix#L76-L83 "debugFeatures"), `debugFeatures`).

## Firmware and its licence

Both drivers link their firmware into the capsule with `include_bytes!`, so no filesystem access is needed at boot ([`userland/capsule_driver_rtl8821ce/src/fwload/image.rs:13`](../../../../userland/capsule_driver_rtl8821ce/src/fwload/image.rs#L13 "include_bytes"), `include_bytes`). The files sit in [nonos-bootloader/firmware/realtek/](../../../../nonos-bootloader/firmware/realtek/) and [nonos-bootloader/firmware/intel/](../../../../nonos-bootloader/firmware/intel/). They are vendor binaries from the linux-firmware project, not AGPL code. Their licences allow binary redistribution without modification, with the notice kept, and forbid reverse engineering: read [the Realtek licence](../../../../nonos-bootloader/firmware/realtek/LICENSE) and [the Intel licence](../../../../nonos-bootloader/firmware/intel/LICENSE).

## Tests on 2026-12-21

The flake runs each proof crate with `cargo test --release`, overflow checks on, and then clippy with warnings denied ([`tools/nix/checks.nix:112-121`](../../../../tools/nix/checks.nix#L112-L121 "testArgs"), `testArgs`, `clippy`). On this commit: The counts below are host `cargo test` runs on 2026-12-21.

| Crate | Result | What it covers |
|---|---|---|
| `rtl8821ce_proofs` | passed, 268 tests | the RTL8821CE driver against a modelled register file |
| `iwlwifi_proofs` | passed, 257 tests | the iwlwifi driver against a modelled device |
| `nonos_wifi_core_proofs` | passed, 414 tests | RSN, SAE vectors, handshakes against a simulated access point, receive checks |
| `wifi_panel_proofs` | passed, 54 tests | the panel flow, the join wire format, the saved list |
| `net_core_proofs` | passed, 181 tests | autojoin timing, the link watch, the DHCP lease wait |

To run one yourself:

```sh
cd userland/nonos_wifi_core_proofs && cargo test --release --config profile.release.overflow-checks=true
```

Not tested in this release.
