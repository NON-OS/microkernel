# Reproduce the proofs: Verus, Kani and the host proof crates

Steps 4 to 6: run the Verus and Kani proofs and the host proof crates; part of [Reproduce the proofs](reproduce-the-proofs.md).

## 4. Verus

```sh
VERUS=0.2026.06.28.1847ab3
rustup toolchain install 1.96.0-x86_64-unknown-linux-gnu
curl -fsSL -o verus.zip \
  "https://github.com/verus-lang/verus/releases/download/release/${VERUS}/verus-${VERUS}-x86-linux.zip"
unzip -q verus.zip -d "$HOME/verus"
export PATH="$HOME/verus/verus-x86-linux:$PATH"

cd verification/verus
verus --crate-type=lib src/lib.rs
```

The Verus crate mounts no kernel file. It restates the bit operations in its own specifications, so a kernel change does not reach it; `verification/README.md` says so ([verification/README.md](../../verification/README.md#L52 "kernel file")). The pins are those of the workflow ([`.github/workflows/verify.yml:146`](../../.github/workflows/verify.yml#L146 "VERUS_VERSION")).

## 5. Kani

```sh
cargo install --locked kani-verifier --version 0.67.0
cargo kani setup

for crate in kernel_proofs driver_proofs nvme_proofs usb_msc_proofs \
    virtio_blk_proofs virtio_net_proofs e1000_proofs rtl8139_proofs \
    xhci_proofs sync_proofs mechanism_proofs wallet_proofs arch_paging_proofs \
    crypto_proofs nonos_mac nonos_nox_broker nonos_nox_license \
    nonos_nox_receipt bt_usb_proofs shield_core; do
  ( cd "userland/$crate" && cargo kani --output-format terse )
done
( cd nonos-attest-path && cargo kani --output-format terse )
( cd nonos-bootloader/boot_proofs && cargo kani --output-format terse )
```

The crate list is the matrix of the `proof-crates-kani` job ([`.github/workflows/verify.yml:156`](../../.github/workflows/verify.yml#L156 "proof-crates-kani")), and the Kani version its install step ([`.github/workflows/verify.yml:203`](../../.github/workflows/verify.yml#L203 "kani-verifier")).

## 6. Host proof crates

Each `userland/*_proofs` crate pulls the shipped source in through `#[path]` and runs it as ordinary tests:

```sh
cd userland/fs_proofs && cargo test --release
```

`nix flake check` ([Everything at once, with Nix](reproduce-the-proofs.md#everything-at-once-with-nix)) runs all of them. On 2026-12-19 there are 260 proof crates (`proof_crates` in `verification/evidence/EVIDENCE.json`).
