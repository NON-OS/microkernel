# FAQ: Audits and proofs

Part of [FAQ](faq.md).

## Audits and proofs

This release claims no independent security audit. What it has is [proof
crates](glossary-peer-list.md#proof-crate) that test the shipped kernel and capsule source
on the host, run by `nix flake check`; Lean 4 models in `verification/lean/`;
and a list of everything NONOS trusts without proof,
[verification/ASSUMPTIONS.md](../../verification/ASSUMPTIONS.md). [Design
principles](design-principles-proofs-live-next.md#proofs-live-next-to-the-code)
gives the results on this commit, failures included, and [Tests and
proofs](../contributing/tests-and-proofs.md) says how to run them.

## The licence

NONOS is free software under the GNU Affero General Public License, version 3
([LICENSE](../../LICENSE)). The header of each source file adds "or (at your option)
any later version". Vendored code under `third_party/` keeps its own licence, as
in `third_party/minimp3/LICENSE`, and device firmware under
`nonos-bootloader/firmware/` keeps the terms of its vendor, as in
`nonos-bootloader/firmware/realtek/LICENSE`.

## Contributing

Start with [CONTRIBUTING.md](../../CONTRIBUTING.md) and
[Contributing](../contributing/README.md). The build needs Nix with flakes
turned on, plus `git` and GNU `make`; every compiler and tool comes from the
flake ([Toolchain](../build/toolchain.md)). [Build](../build/README.md) and
[Make targets](../build/make-targets.md) give the commands, and
[Review](../contributing/review.md) says what a change is held to. To write your
first program, [Writing an app](../userland/writing-an-app.md) builds a windowed
app step by step.

## Reporting a security problem

Report it privately, not in a public issue. [SECURITY.md](../../SECURITY.md) and
[Reporting a vulnerability](../security/reporting-a-vulnerability.md) say how.

## Where this comes from

The source behind the answers above, at the commit in the footer.

- Running Linux programs
  - The Linux tools of the store: `linux` in `tools/nix/store.json:100`.
- Hardware NONOS runs on
  - The RTL8821CE ids: `RTL8821CE_DEVICE_IDS` in
    [`userland/capsule_driver_rtl8821ce/src/constants/pci.rs:25`](../../userland/capsule_driver_rtl8821ce/src/constants/pci.rs#L25 "RTL8821CE_DEVICE_IDS").
  - The Intel LPSS I2C ids, even ones only: `device_info` in
    [`userland/capsule_driver_i2c_pci/src/constants/device_info.rs:30-39`](../../userland/capsule_driver_i2c_pci/src/constants/device_info.rs#L30-L39 "device_info").
  - The HD Audio classes and the SST exception: `is_candidate` in
    [`userland/capsule_driver_hda/src/discover/candidate.rs:28-38`](../../userland/capsule_driver_hda/src/discover/candidate.rs#L28-L38 "is_candidate").
- Trying NONOS in a virtual machine
  - What each profile carries: `profiles` in [`tools/nix/config.nix:109-157`](../../tools/nix/config.nix#L109-L157 "profiles").
- What happens at shutdown
  - The Power key notice: `POWER_OFF_UNAVAILABLE` in
    [`userland/capsule_desktop_shell/src/state/system_key.rs:58`](../../userland/capsule_desktop_shell/src/state/system_key.rs#L58 "POWER_OFF_UNAVAILABLE").
- Without a TPM
  - The text of the Hardened entry: `Hardened` in
    [`nonos-bootloader/src/bootmenu/entries.rs:49-51`](../../nonos-bootloader/src/bootmenu/entries.rs#L49-L51 "Hardened").
  - The modes that need a TPM: `requires_tpm` in
    [`nonos-bootloader/src/menu/types/mode.rs:57-58`](../../nonos-bootloader/src/menu/types/mode.rs#L57-L58 "requires_tpm").
  - The volume key comes from the TPM: `derive_for_kernel` in
    [`src/security/tpm/machine_key/kernel_label.rs:37-47`](../../src/security/tpm/machine_key/kernel_label.rs#L37-L47 "derive_for_kernel").
  - The passphrase call, which no capsule calls: `mk_data_volume_passphrase` in
    [`userland/libc/src/data.rs:95`](../../userland/libc/src/data.rs#L95 "mk_data_volume_passphrase").
  - The keyring answers `ENOENT` without a TPM:
    [`userland/capsule_keyring/src/server/handlers/vault_seal.rs:56-60`](../../userland/capsule_keyring/src/server/handlers/vault_seal.rs#L56-L60 "ENOENT").
