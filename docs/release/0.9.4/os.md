# 0.9.4 rows: the operating system

Kernel, boot, drivers, storage and network. Roadmap:
[os.md](../../roadmap/os.md), [hardware.md](../../roadmap/hardware.md),
[privacy.md](../../roadmap/privacy.md).

## Kernel and boot

| Row | Gate | Area | Status |
|---|---|---|---|
| O-K1 | first boot to the City in under 2 minutes, recorded on the HP laptop and under KVM | kernel | open |
| O-K2 | every later boot to the City in under 15 seconds, same machines | kernel | open |
| O-K3 | system call latency against Linux and a formally verified microkernel on the same machine, published (median and p99, 10^6 calls) | kernel | open |
| O-K4 | IPC round trip against a formally verified microkernel and Linux pipes, published | kernel | open |
| O-K5 | context switch time against Linux, published | kernel | open |
| O-K6 | boot time and resident memory at the desktop against Linux, published | kernel | open |
| O-K7 | the trusted core reduced to the target object model (docs/architecture/08-target-syscall-surface.md): every remaining call in the table, none outside it | kernel | open |
| O-K8 | every unsafe block carries a SAFETY comment that names its invariant; the ratchet at 0 | kernel | built, a static check: [`tools/ratchets/safety_comments.py`](../../../tools/ratchets/safety_comments.py) reports 0 listed, 0 found over src, userland, nonos-bootloader, nonos-mldsa65 and nonos-sign, and `tools/ratchets/safety-comments.txt` lists no file; run in [`nonos-ci/run-static-checks.sh`](../../../nonos-ci/run-static-checks.sh) |
| O-K9 | every system call, IPC message and parser has a fuzz target running continuously; crashes triaged within a day. Network receive paths so far: virtio_net_rx, vmxnet3_rx, e1000_rx, e1000e_rx, igb_rx and igc_rx, about 14.4 of 24 hours each, 2.3 billion executions in all, no crash, leak or timeout | kernel | open |
| O-K10 | a kernel fault writes a local crash record (never sent without a yes) and reboots to the last good slot, shown on a booted image | kernel | open |
| O-K11 | parked lend frames returned after the fence: a block lend parked until the next answer of its driver (src/hardware/broker/dma/import/fence.rs) gives its frames back to the allocator once fenced, through a releasable quarantine. In code: the park holds its runs as lent (src/memory/phys/quarantine_lent.rs), frees swallowed meanwhile are made once the fenced unmap is confirmed, proved in kernel_proofs surface_import; a lend drained with no answer, or whose unmap the unit will not confirm, still keeps its frames for good | kernel | open |
| O-K12 | MkDriveProof on a booted image: a /pkg program run by capsule_linux is admitted on the kernel walk of the packages drive, its digest in the family seal under DRIVE, with no zk trailer beside it. TCB growth: nonos_pkg_drive without its signature code, 1655 lines (889 code), and 150 lines of the kernel (walk.rs, drive_proof.rs, drive_proof_rule.rs; [`src/syscall/microkernel/drive_proof.rs:50`](../../../src/syscall/microkernel/drive_proof.rs#L50 "sys_drive_proof")) | kernel | open |
| O-K13 | the refusals of MkDriveProof on a booted image: a drive swapped during the walk (ESTALE), a flipped chunk (EIO), and a dev drive on a release image (never kept) | kernel | open |
| O-K14 | MkDevRun: `nonos dev run` on a release Terminal, through one call that starts a program this machine built only under its own tag for exactly the caps asked, inside `LOCAL_CEILING` and the caps of the caller, with a narrow tagger in place of LocalSign (docs/proposals/mk-dev-run.md). This release ships the design only | kernel | open |

## Drivers

Each at the device rated speed on real hardware, through the IOMMU, its
receive and command paths fuzzed.

| Row | Gate | Area | Status |
|---|---|---|---|
| O-D1 | NVMe at 90% of the drive rated sequential read and write | platform | open |
| O-D2 | SATA AHCI at rated speed | platform | open |
| O-D3 | USB 2 and USB 3 mass storage and HID; hot plug 1,000 times | platform | open |
| O-D4 | USB-C with power delivery and display alternate mode | platform | open |
| O-D5 | Wi-Fi: Intel (iwlwifi), MediaTek and Realtek, WPA2 and WPA3, throughput against Linux | platform | open |
| O-D6 | Ethernet: e1000 family, Realtek and virtio at line rate | platform | open |
| O-D7 | HD Audio playback and capture, no underrun over 1 hour | platform | open |
| O-D8 | touchpads over i2c-HID and SPI-HID, gestures | platform | open |
| O-D9 | Intel display: native resolution, two monitors, mode setting | platform | open |
| O-D10 | webcams over UVC, captured frames shown | platform | open |
| O-D11 | Bluetooth keyboard, mouse and audio | platform | open |
| O-D12 | smart cards over CCID and FIDO2 keys over HID | platform | open |
| O-D13 | ACPI battery state, lid, brightness and thermal zones | platform | open |
| O-D14 | suspend and resume 100 times, every device back | platform | open |
| O-D15 | every DMA-capable driver maps only through the IOMMU; a device DMA outside its map is refused and recorded | platform | open |

## Storage

| Row | Gate | Area | Status |
|---|---|---|---|
| O-S1 | the on-disk file system survives 10,000 power cuts under load with no corruption (existing O-FS) | platform | open |
| O-S2 | snapshots: take, list, roll back; a rollback restores bytes exactly | platform | open |
| O-S3 | every byte at rest encrypted, keys sealed to the TPM; a disk read on another machine shows no plaintext | platform | open |
| O-S4 | external FAT, exFAT and ext4 read and write; NTFS read | platform | open |
| O-S5 | a quota per application, refused beyond it | platform | open |
| O-S6 | trash and restore from the file manager | platform | open |
| O-S7 | secure erase on request, verified by reading the freed blocks | platform | open |

## Network

| Row | Gate | Area | Status |
|---|---|---|---|
| O-N1 | the full stack (IPv4, IPv6, TCP, UDP, DHCP) passes its conformance suites | desktop | open |
| O-N2 | Tor and Nym are the only routes out; a raw socket to the internet is refused (PV2) | desktop | open |
| O-N3 | each application chooses Tor or Nym in its grant | desktop | open |
| O-N4 | DNS only inside the tunnel; a capture shows no port 53 or DoH outside it | desktop | open |
| O-N5 | time synchronised without clear NTP; clock error under 1 second after an hour | desktop | open |
| O-N6 | the certificate store updated only through signed updates | desktop | open |
| O-N7 | throughput and latency against Linux on the same machine (existing O-NET) | desktop | open |
| O-N8 | the Tor client against Arti and C Tor, the Nym client against Nym (existing CMP-NET) | desktop | open |
| O-N9 | Wi-Fi joins from the City, the password in the keyring | desktop | open |
| O-N10 | a captive portal is shown in a confined browser window, never auto-followed | desktop | open |
| O-N11 | a network change leaves no connection outside the tunnel, capture over 24 hours | desktop | open |
| O-N12 | every outgoing request listed in one page the user can read (PV-L) | desktop | open |
