# Test machines

| Machine | What it proves | How it is driven |
|---|---|---|
| KVM build host | every RAM class with memory caps (4, 8, 16, 32 GB); every selftest lane; the release gate (`tools/kvm-host/gate.sh`) | remote runners, each with its own checkout and QEMU ports |
| HP laptop, 8 GB, MX550 | bare-metal x86_64, the 8 GB class, a real laptop NVMe, Wi-Fi and battery | a network KVM (screen and keyboard over the network), a switched power outlet, a runner on a machine beside it |
| MacBook Air M5, 24 GB | native Apple silicon ([apple.md](apple.md)); MLX and llama.cpp under macOS as the reference | booted on the hardware; photographs of the panel |
| a 16 GB laptop | the 16 GB records (70B for 32 agents) | as the HP |
| a 4 GB machine | the floor: NØNOS and a model running at all | as the HP |
| rented bare metal, by the hour | 64 GB and larger classes, PCIe Gen5 NVMe, AVX-512 and AMX CPUs | per job |

On the build host, release jobs stop when free disk falls below 70 GB.
The 64 GB class needs about 81 GB of disk and runs on a rented machine.

## Hardware evidence

No claim reads "works on all hardware". Each claim names its evidence, and
the evidence is in three tiers:

1. **Emulated matrix** ([docs/hardware/emulated-matrix.md](../hardware/emulated-matrix.md)).
   Every booted configuration runs selftest and writes a receipt.
   Configurations cover CPU models and feature levels, firmware builds,
   every device model NØNOS has a driver for, memory sizes, core counts,
   and the aarch64 and riscv64 virt machines.
2. **Real-world firmware replay** ([docs/hardware/corpus.md](../hardware/corpus.md)).
   Real laptops' and servers' ACPI tables are replayed into the decoders
   and the AML interpreter on a host, so they meet real firmware without
   the machine.
3. **Hardware receipts** ([docs/hardware/hwreport.md](../hardware/hwreport.md)).
   `nonos hwreport` runs on a real machine, takes its device inventory, the
   selftest and the benchmarks, and returns a receipt signed by that
   the TPM of the machine. The compatibility list is made only of these receipts,
   and each row names the receipt behind it.

Speeds (Tide, NVMe, frames per second) count only from tier 3, or from
rented bare metal reported as such. The figure of an emulator is never called a
hardware figure.

## Release gates

| Row | Gate |
|---|---|
| H1 | the HP boots NØNOS bare metal from USB to the desktop; photograph and log |
| H2 | the installer writes NØNOS to the NVMe of the HP beside or instead of Windows, encrypted, and it boots |
| H3 | Wi-Fi, keyboard, touchpad, battery and suspend work on the HP |
| X2 | the boot of every lab machine recorded with commit and image hash |
| BK | Vault backups to a paired machine and a USB drive, restored |
| T15 | the choice of the hardware planner on each lab machine within 10% of the best found by search |
