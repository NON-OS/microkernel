# Release evidence for NONOS 0.9.3

One record for each run behind the 0.9.3 release notes. Unless a record says
otherwise, a boot here is a development image (throwaway keys, path-only
attestation) under QEMU TCG, not a sealed release image and not real hardware.
Each record keeps its screenshots; serial logs are summarised in the record.

- [app-windows](app-windows/README.md): Linux programs in their own windows, eight screenshots
- [boot](boot/README.md): Boots on QEMU (TCG)
- [boot-1](boot-1/README.md): Boot 1: the Standard development image with nine Linux recipes
- [boot-2](boot-2/README.md): Boot 2: Linux catalogue apps on the Standard development image
- [boot-3](boot-3/README.md): Boot 3: the store proof and gpg after the prlimit fix
- [drivers/e1000](drivers/e1000/README.md): e1000 on QEMU: a DHCP lease through the card
- [drivers/e1000e](drivers/e1000e/README.md): e1000e on QEMU: a DHCP lease through the card
- [drivers/igb](drivers/igb/README.md): igb on QEMU: a DHCP lease through the card
- [drivers/pcnet](drivers/pcnet/README.md): pcnet on QEMU: a DHCP lease through the card
- [drivers/rtl8139](drivers/rtl8139/README.md): rtl8139 on QEMU: a DHCP lease through the card
- [drivers/rtl8821ce](drivers/rtl8821ce/README.md): RTL8821CE: Wi-Fi on an HP laptop (real hardware)
- [drivers/tulip](drivers/tulip/README.md): tulip on QEMU: a DHCP lease through the card
- [drivers/vmxnet3](drivers/vmxnet3/README.md): vmxnet3 on QEMU: a DHCP lease through the card
- [gate-1](gate-1/README.md): Gate boot, 26 October 2026
- [gate-2](gate-2/README.md): Gate boot, 26 October 2026
- [gate-3](gate-3/README.md): Gate boot, 25 October 2026
- [gpu-iommu-intel-1](gpu-iommu-intel-1/README.md): gpu: boot on the Intel IOMMU lane, 25 October 2026
- [gpu-iommu-intel-2](gpu-iommu-intel-2/README.md): gpu: boot on the Intel IOMMU lane, 25 October 2026
- [gpu-iommu-intel-3](gpu-iommu-intel-3/README.md): gpu: gate boot, MkBootLogo retired, 25 October 2026
- [gpu-iommu-intel-4](gpu-iommu-intel-4/README.md): gpu: gate boot, Settings card notes wrapped
- [gpu-iommu-intel-5](gpu-iommu-intel-5/README.md): gpu: gate boot, 25 October 2026
- [gpu-iommu-intel-6](gpu-iommu-intel-6/README.md): gpu: gate boot, the band glyphs and Settings' address row
- [gpu-no-iommu-1](gpu-no-iommu-1/README.md): Boot without an IOMMU, 25 October 2026
- [gpu-no-iommu-2](gpu-no-iommu-2/README.md): gpu: boot without an IOMMU, 25 October 2026
- [gpu-smp1-iommu-intel](gpu-smp1-iommu-intel/README.md): gpu: one-processor boot, a starved compositor keeps its frame
- [gui-foot](gui-foot/README.md): foot, a Wayland terminal, in the NØNOS frame
- [gui-frame](gui-frame/README.md): Linux windows in the NØNOS frame
- [gui-keepassxc](gui-keepassxc/README.md): KeePassXC in the NØNOS frame
- [gui-large-installs](gui-large-installs/README.md): Large Linux installs on the heap fix
- [gui-store-tty-open](gui-store-tty-open/README.md): The Marketplace runs a terminal program in the Terminal
- [gui-swayimg](gui-swayimg/README.md): swayimg, the first Linux window program drawn on NØNOS
- [gui-telegram](gui-telegram/README.md): Telegram Desktop in the NØNOS frame
- [isolation](isolation/README.md): Isolation
- [kernel-update](kernel-update/README.md): Kernel update on QEMU: prepare, update with a new bootloader, the data volume opens
- [ksec-browser-palette](ksec-browser-palette/README.md): ksec: the browser address bar and the 2048 palette, booted, 26 October 2026
- [ksec-iommu-intel-1](ksec-iommu-intel-1/README.md): ksec: unit 1 (load and tool bounds) booted, 25 October 2026
- [ksec-iommu-intel-2](ksec-iommu-intel-2/README.md): ksec: booted, 25 October 2026
- [ksec-terminal-gui](ksec-terminal-gui/README.md): ksec: a GUI app from the Terminal, booted, 25 October 2026
- [ksec-windows](ksec-windows/README.md): ksec: windows that hold their apps, refusals with reasons, booted, 25 October 2026
- [kvm-box-refusals](kvm-box-refusals/README.md): A Linux program tries to get out of its box, under KVM
- [kvm-guest-gate](kvm-guest-gate/README.md): A Linux wallet reaches its node over Tor and Nym, under KVM
- [lock](lock/README.md): Lock runs, 27 October 2026
- [paging-lock](paging-lock/README.md): The paging-lock fix, booted with MkGetPid back
- [paging-lock/mkgetpid-4cpu](paging-lock/mkgetpid-4cpu/README.md): Mkgetpid 4cpu
- [regression-paging-lock](regression-paging-lock/README.md): Regression: page-table lock waits at boot
- [shared-maps](shared-maps/README.md): A stored file mapped shared, as LMDB maps one
- [terminal-00-baseline](terminal-00-baseline/README.md): Terminal 00 baseline
- [terminal-01-search](terminal-01-search/README.md): Terminal 01: history search, booted 25 October 2026
- [terminal-02-hints](terminal-02-hints/README.md): Terminal 02: the hint bar, booted 25 October 2026
- [terminal-03-geometry](terminal-03-geometry/README.md): Terminal 03: where it opens and where the prompt sits, booted 25 October 2026
- [terminal-04-ctrl-alt-t](terminal-04-ctrl-alt-t/README.md): Ctrl+Alt+T, booted 25 October 2026
- [terminal-05-prompt](terminal-05-prompt/README.md): Terminal 05 prompt
- [terminal-06-contrast](terminal-06-contrast/README.md): Terminal 06: WCAG AA on every theme, booted 25 October 2026
- [terminal-07-tab-list](terminal-07-tab-list/README.md): Terminal 07: The list of Tab, booted 25 October 2026
- [terminal-08-emblem](terminal-08-emblem/README.md): Terminal 08: the 3D emblem, booted 25 October 2026
- [terminal-09-market](terminal-09-market/README.md): Terminal 09: market list, booted 25 October 2026
- [terminal-10-theme-picker](terminal-10-theme-picker/README.md): Terminal 10: the theme picker, booted 25 October 2026
- [terminal-11-first-run](terminal-11-first-run/README.md): Terminal 11: the first screen, booted 25 October 2026
- [terminal-12-latency](terminal-12-latency/README.md): Terminal 12: keystroke to screen, booted 25 October 2026
- [terminal-13-split](terminal-13-split/README.md): Terminal 13: split view, booted 25 October 2026
- [terminal-14-gate](terminal-14-gate/README.md): Terminal 14: the gate boot, booted 26 October 2026
- [wallet-no-tpm-kvm](wallet-no-tpm-kvm/README.md): Creating a wallet on a machine with no TPM, under KVM
