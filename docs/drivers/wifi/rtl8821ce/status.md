# Reading what the driver did

On a build that grants Debug, the driver writes one [serial console](../../../overview/glossary-rollback-index.md#serial-console) line per bring-up step through `mk_debug` ([`userland/capsule_driver_rtl8821ce/src/status.rs:32-33`](../../../../userland/capsule_driver_rtl8821ce/src/status.rs#L32-L33 "line"), `line`). The standard profile keeps the `capsule-serial-debug` feature that grants it, and the hardened profile drops it ([`tools/nix/config.nix:76-92`](../../../../tools/nix/config.nix#L76-L92 "debugFeatures"), `debugFeatures`). The Terminal `log` command shows the recent lines of the kernel and keeps only those naming the words you give ([`userland/capsule_terminal/src/command/builtin/log.rs:18-21`](../../../../userland/capsule_terminal/src/command/builtin/log.rs#L18-L21 "mk_log_tail"), `mk_log_tail`):

```sh
log rtl8821ce
```

Not tested in this release.

Without Debug those lines are dropped, and the stage line of the Settings Wi-Fi panel is the record.

## Tests

`rtl8821ce_proofs` compiles the source of the driver itself with `#[path]` and runs it against a modelled register file: power sequence, efuse, firmware staging and download, MAC and PHY tables, the rings, the scan, the hidden-network probe, association, key install and the refusal of unknown frames. The flake check `proofs-rtl8821ce_proofs` passed with 171 tests on this commit, and `proofs-nonos_wifi_core_proofs` with 70.

```sh
cd userland/rtl8821ce_proofs && cargo test --release --config profile.release.overflow-checks=true
```

Not tested in this release.
