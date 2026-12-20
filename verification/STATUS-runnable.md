# Verification status: runnable proofs

Part of [the verification status](STATUS.md): the command that runs the host
proof crates and the pass counts of the last local run.

## Runnable proofs

Command:

```sh
for c in crypto_proofs net_proofs kernel_proofs driver_proofs usb_proofs \
         fs_proofs stark_proofs nvme_proofs usb_msc_proofs \
         virtio_net_proofs xhci_proofs virtio_blk_proofs e1000_proofs \
         rtl8139_proofs; do
  ( cd userland/$c && PATH="$HOME/.cargo/bin:$PATH" cargo test --release )
done
( cd nonos-bootloader/boot_proofs && PATH="$HOME/.cargo/bin:$PATH" cargo test --release )
```

Result, summed over the test binaries of each crate:

```text
crypto_proofs        96 passed; 0 failed
net_proofs           81 passed; 0 failed
kernel_proofs      3467 passed; 0 failed
driver_proofs        20 passed; 0 failed
usb_proofs          155 passed; 0 failed
fs_proofs           578 passed; 0 failed
stark_proofs        207 passed; 0 failed
nvme_proofs         200 passed; 0 failed
usb_msc_proofs      136 passed; 0 failed
virtio_net_proofs    88 passed; 0 failed
xhci_proofs         296 passed; 0 failed
virtio_blk_proofs    79 passed; 0 failed
e1000_proofs         50 passed; 0 failed
rtl8139_proofs       47 passed; 0 failed
boot_proofs          79 passed; 0 failed
```
