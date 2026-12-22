# Standard image inventory: findings

This page lists what the inventory found that is not OS functionality, and the evidence in the docs that points at nothing.

## Not OS functionality, and where each is wired in

Listed for the maintainers' decision; nothing here is removed without it. Base
551bbd3470. "Embedded" means the standard kernel (`microkernel-full-gui` +
`nonos-server`) carries the image; "on every disk" means the store set that
`mk/40-boot-disk.mk` (`NONOS_STORE_DEMO_ENTRIES`, "every store a NONOS disk
carries, the QEMU disk and the stick") and `tools/nix/store.json`
(`demo`) pack onto install media; "signed" means the hash of the binary is in
every release receipt (`receipts/{standard,hardened,airgapped,core,qemu,dev}.json`)
and its manifest and id cert are in `nonos-data/trust/capsules/`, with
publisher keys in `nonos-data/trust/keys/key-manifest.json`.

| capsule | what it is | how it ships | wired in (besides its own directory) |
|---|---|---|---|
| `capsule_snake` | a game | embedded (`nonos-capsule-snake` via `microkernel-desktop-offline`), signed | kernel: `src/userspace/capsule_snake/`, `apps.rs`, `init/spawn_plan/apps.rs`, `init/instance_spawn/{apps_desk,named,service}.rs`, `from_vfs/load/baked_apps.rs`, `runner/profile_refuse.rs`, `services/registry/system_names.txt` (`app.snake`, `.1`, `.2` and their reply endpoints); desktop: `capsule_desktop_shell/src/state/apps/table.rs`, toolkit icons; proofs: `apps_proofs/src/snake_tests.rs`, `spawn_bound_proofs/src/tests/instance.rs`, `desktop_proofs/.../openers.rs`, `demo_screen_proofs/.../app_census.rs`; `tools/nonos-config`, `scripts/baselines/untested-crates.txt`; 63 doc pages. Reported removed from public main today; at 551bbd3470 the capsule is still present on public main |
| `capsule_game_2048` (`com.example`) | a game | on every disk, signed | `mk/20-build.mk`, `mk/40-boot-disk.mk`, `tools/nix/{capsules,store,inputs}.json`; proofs: `demo_screen_proofs` (`app_windows.rs`, `game_2048_palette.rs`, `main.rs`), `kernel_proofs/src/name_rule/tests.rs` |
| `capsule_gui_demo` (`com.example`) | a demo app | on every disk, signed | as 2048, and it is the reference package of the `.nonos` format: `tools/nonos-pack/tests/{admission_equiv,roundtrip}.rs` and `fixtures/`, `capsule_installer/.../pkg_verify.rs`, `capsule_desktop_shell/.../pkg_decode.rs`, `capsule_terminal/.../nox/pkg/summary.rs`, `tools/nonos-market-catalogue`. Removing it needs a production package to stand in as the fixture first |
| `capsule_hello` | hello-world app | signed; `nonos-capsule-hello` is in no image profile | `src/userspace/capsule_hello/`, `apps.rs`, `docs/userland/writing-an-app.md` uses it as the example app |
| `capsule_mdview` (`com.example`) | markdown viewer, a port example | signed, not on the disk or embedded | `apps_proofs/src/mdview*_tests.rs`, `demo_screen_proofs`, `policy_client/Cargo.toml` |
| `capsule_qrgen` (`com.example`) | QR generator, a port example | signed, not on the disk or embedded | `kernel_proofs/src/registry_names/form_tests.rs`, `demo_screen_proofs`, `policy_client/Cargo.toml` |
| `capsule_egui_proof`, `capsule_std_proof` | proofs that unmodified crates run | on every disk, signed | `mk/40-boot-disk.mk`, `tools/nix/store.json`; legitimate as tests, questionable on install media |
| `capsule_proof_io` | first-user-binary proof | embedded in standard, but init spawns it only with `capsule-serial-debug`, which standard drops (`src/userspace/init/entry.rs`): shipped and never run | `src/userspace/capsule_proof_io/`, init `run_user_entry_proof` |
| `capsule_tokio_smoke`, `capsule_input_proof`, `capsule_input_probe`, `capsule_smp_stress` | smoke and probe capsules | signed (tokio-smoke, input-*) or not; no image profile enables them | their kernel mirrors and proofs |
| `capsule_{csview,dotenv-linter,grex,huniq,jsonxf,pastel,tokei}` | ported command-line tools | signed | judgment for the maintainers: they are user tools, not OS functionality, and each is a third-party crate to keep patched |

## Evidence that points at nothing

- 14 kernel, ABI and security doc pages cite kernel files that do not exist
  at 551bbd3470 (the directory exists, the file does not; each named as `kernel:path`, a path in the tree at that commit): `kernel:src/process/caps.rs`
  (3 pages: `docs/abi/capabilities-changing-capabilities-at.md`,
  `docs/abi/syscalls-the-capability-check.md`,
  `docs/kernel/capabilities-granting-and-revoking.md`);
  `kernel:src/syscall/microkernel/dma.rs` (`docs/abi/broker-the-calls-dma-pio.md`,
  `driver_broker_abi.md`, `errors.md`); `kernel:src/syscall/microkernel/time.rs`
  (`docs/abi/errors.md`, `docs/kernel/timers.md`,
  `docs/security/tls-and-certificates.md`);
  `kernel:src/syscall/microkernel/device_release.rs` and
  `kernel:src/hardware/broker/claim/retire.rs` (`docs/kernel/hardware-broker-revocation.md`,
  `docs/internals/hardware-broker-gate.md`); `kernel:src/hardware/broker/claim/still_held.rs`
  (`docs/kernel/hardware-broker-mmio-dma.md`);
  `kernel:src/kernel_core/surface_registry/pin/dma_held.rs` (`docs/kernel/smp-lock-waits.md`);
  `kernel:src/arch/x86_64/iommu/amd_vi/intr.rs` (`docs/kernel/iommu-the-posture-line.md`);
  `kernel:src/arch/x86_64/amd_vi/dte.rs` (`docs/security/checking-the-claims-every-capability-and.md`);
  `kernel:src/arch/x86_64/acpi/power_button.rs` (`docs/hardware/matrix-sources.md`,
  `docs/security/device-secrets-and-keys.md`); `kernel:src/arch/aarch64/security/pac/init.rs`
  (`docs/architectures/aarch64.md`); `kernel:src/security/entropy_capsule/capability.rs`
  (`docs/security/randomness-services.md`); `kernel:src/drivers/virtio_rng`
  (`docs/security/audits/drivers/media.md`);
  `kernel:src/userspace/capsule_driver_usb_hid/client/probe.rs`
  (`docs/security/audits/drivers/usb-hid-and-input.md`). A claim checked
  against a file that is not there is not checked. Found by resolving every
  path in every `.md` against the tree and against the directory of the citing file; crate-relative and upstream paths were set aside by hand, so
  this list is the certain part, not all of it.
- `docs/abi/ipc-who-may-send.md` says a send to the keyring needs only
  IPC; `src/services/registry/policy.rs` KEY_SERVICES adds the Keyring bit
  (found by the native-git session while designing credential storage).
- 32 of 140 `nonos-capsule-*` features are enabled by no image profile in
  `tools/nix/config.nix` (standard, server, hardened, airgapped, qemu, dev,
  selftest, gauntlet, core), among them `hello`, `std-proof`, `tokio-smoke`,
  `input-proof`, `input-probe`, `shield-vectors`, `ripgrep`, `sd`, `clock`,
  `image-viewer`, `payment`, `nonos-install`, the legacy split network stack
  (`net-l2`, `-ip`, `-udp`, `-tcp`, `-dhcp`, `-dns`, `-ntp`, built only by the
  make `microkernel-net-*` lanes) and 14 drivers (`ax88179`, `ccid`,
  `cdc-acm`, `fido`, `gpio`, `intel-display`, `netvsc`, `rtl8153`, `spi`,
  `spi-hid`, `storvsc`, `usb-mic`, `uvc`). Their proofs pass against code no
  flake image boots. `docs/hardware/coverage-parts.tsv` says so for the
  drivers it lists ("driver exists, in no image", "held out of Standard"), so
  that table is honest; the 2026-10-25 serial logs under
  `docs/hardware/evidence/` name `ccid`, `fido` and `uvc`, from a build no
  profile produces today.
