# Emulated hardware matrix

`tools/hwmatrix` writes this page from the result records in
`evidence/hwmatrix`; do not edit by hand. Each row boots the selftest image
under QEMU with one thing changed from the baseline, and passes only when
the attack suite runs to its end, `nonos-ci/attack_suite_check.py --boot
capsule` passes its log, and every device line the row expects is in it.

These are emulator results. A row here says what NØNOS did on the QEMU model
of a part, on the runner named in its record, at the commit named there. It
is not a hardware result, and no speed is taken from it. A record is shaped
as a receipt (`abi/receipt_chain.md`): its id is the BLAKE3 of its fields.
No TPM quotes it.

Rows that need KVM name the features TCG lacks; they were not booted. A row
asking for more memory than the runner has runs on file-backed memory when
the disk of the runner can hold it, and says so; past both, it is a runner limit.
Failures are listed with their codes in [failures.md](failures.md).

Records: 2 fail, 2 needs-kvm, 21 pass, 1 runner-limit.

| Row | Axis | Configuration | Status | Codes | Record |
|---|---|---|---|---|---|
| `x86-baseline` | baseline | x86_64, q35, launcher default, ovmf, 4 GiB, 1 CPU | pass | - | `ef96cb272207a0af` |
| `x86-cpu-qemu64` | cpu | x86_64, q35, qemu64, ovmf, 4 GiB, 1 CPU | pass | - | `e1764990ce5de845` |
| `x86-cpu-Skylake-Client` | cpu | x86_64, q35, Skylake-Client, ovmf, 4 GiB, 1 CPU | pass | - | `702490115c4dbf7a` |
| `x86-cpu-Icelake-Server` | cpu | x86_64, q35, Icelake-Server, ovmf, 4 GiB, 1 CPU | needs-kvm | TCG lacks avx512f, avx512dq, avx512cd, avx512bw, avx512vl, avx512vbmi, avx512vbmi2, avx512vnni, avx512bitalg, avx512-vpopcntdq | `0e94e8191b13e577` |
| `x86-cpu-SapphireRapids` | cpu | x86_64, q35, SapphireRapids, ovmf, 4 GiB, 1 CPU | needs-kvm | TCG lacks avx512f, avx512dq, avx512ifma, avx512cd, avx512bw, avx512vl, avx512vbmi, avx512vbmi2, avx512vnni, avx512bitalg, avx512-vpopcntdq, amx-bf16, avx512-fp16, amx-tile, amx-int8, avx512-bf16 | `0bb8aaf1f6fa35a3` |
| `x86-cpu-EPYC` | cpu | x86_64, q35, EPYC, ovmf, 4 GiB, 1 CPU | pass | - | `5911e8f7b8452de1` |
| `x86-fw-secboot-ms` | firmware | x86_64, q35, launcher default, ovmf-secboot-ms, 4 GiB, 1 CPU | fail | HWM-FIRMWARE-REFUSED, HWM-SELFTEST | `57b7c69a7e232a66` |
| `x86-dev-nvme` | device | x86_64, q35, launcher default, ovmf, 4 GiB, 1 CPU, NVMe disk | pass | - | `54697901fb9cc466` |
| `x86-dev-ahci` | device | x86_64, q35, launcher default, ovmf, 4 GiB, 1 CPU, SATA disk | pass | - | `d6003312458f27dc` |
| `x86-dev-e1000` | device | x86_64, q35, launcher default, ovmf, 4 GiB, 1 CPU, lane nic=e1000 | pass | - | `c8f101ca15c19781` |
| `x86-dev-e1000e` | device | x86_64, q35, launcher default, ovmf, 4 GiB, 1 CPU, lane nic=e1000e | pass | - | `209d2320ad566219` |
| `x86-dev-rtl8139` | device | x86_64, q35, launcher default, ovmf, 4 GiB, 1 CPU, lane nic=rtl8139 | pass | - | `84c9110ba7916222` |
| `x86-dev-xhci-usb-storage` | device | x86_64, q35, launcher default, ovmf, 4 GiB, 1 CPU | pass | - | `93d1b46b680241ec` |
| `x86-dev-usb-storage` | device | x86_64, q35, launcher default, ovmf, 4 GiB, 1 CPU | fail | HWM-DEVICE, HWM-TIMEOUT | `dc946b5cdcc68542` |
| `x86-dev-tpm-crb` | device | x86_64, q35, launcher default, ovmf, 4 GiB, 1 CPU, swtpm | pass | - | `702e71ed6d480f2d` |
| `x86-dev-tpm-tis` | device | x86_64, q35, launcher default, ovmf, 4 GiB, 1 CPU, lane tpm-tis, swtpm | pass | - | `8407004c7f3ccf93` |
| `x86-mem-2g` | memory | x86_64, q35, launcher default, ovmf, 2 GiB, 1 CPU | pass | - | `99afa2854190e3cf` |
| `x86-mem-8g` | memory | x86_64, q35, launcher default, ovmf, 8 GiB, 1 CPU | pass | - | `8897c0a45dc1c05e` |
| `x86-mem-16g` | memory | x86_64, q35, launcher default, ovmf, 16 GiB, 1 CPU, file-backed memory | pass | - | `4847635b557d76bf` |
| `x86-mem-32g` | memory | x86_64, q35, launcher default, ovmf, 32 GiB, 1 CPU | runner-limit | 32 GiB asked, the runner has 15 GiB of RAM and 21 GiB of disk to back it | `c58e938abde384d0` |
| `x86-smp-2` | smp | x86_64, q35, launcher default, ovmf, 4 GiB, 2 CPU | pass | - | `7653968390ed1da1` |
| `x86-smp-4` | smp | x86_64, q35, launcher default, ovmf, 4 GiB, 4 CPU | pass | - | `66c39622b21a539c` |
| `x86-smp-8` | smp | x86_64, q35, launcher default, ovmf, 4 GiB, 8 CPU | pass | - | `c22e29c14ffd7b6f` |
| `aarch64-virt-gicv2` | arch | aarch64, virt,gic-version=2, max, direct, 1 GiB, 1 CPU | pass | - | `7325000afac1aea8` |
| `aarch64-virt-gicv3` | arch | aarch64, virt,gic-version=3, max, direct, 1 GiB, 1 CPU | pass | - | `ac1a0223738de8f0` |
| `riscv64-virt` | arch | riscv64, virt, rv64,zkr=true, opensbi, 1 GiB, 1 CPU | pass | - | `fa648a28f93b19f4` |
