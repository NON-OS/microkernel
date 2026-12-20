# Checking the security claims yourself: the amnesic boot check

This page covers `scripts/amnesic_boot_check.sh`, which boots a sealed image twice and compares the disk, the system partition and the variable store with what went in.

## The boot check

`scripts/amnesic_boot_check.sh` boots a sealed image (`NONOS_AMNESIC_IMAGE`)
on the data disk `tools/nonos-qemu` lays the store on, for
`NONOS_AMNESIC_TIMEOUT` seconds, then boots it a second time for
`NONOS_AMNESIC_SETTLE` seconds (120 by default) on the disk, system partition
and variable store exactly as the first boot left them (`tools/nonos-qemu
--keep-machine`; without it nonos-qemu lays a fresh partition and a fresh
store on every boot, which once erased the first boot writes before they
were judged). That catches a write left for shutdown, or for the next boot to
find. After every boot it compares with what went in:

- the data disk, byte for byte, naming every changed sector;
- the EFI system partition, which QEMU serves read-write from a directory,
  path for path and file for file;
- the firmware variable store, variable by variable, with
  `tools/nonos-efi-vars`.

`tools/nonos-efi-vars` refuses a store that is not an edk2 NV-data volume
holding an authenticated, formatted, healthy variable store, and refuses a
store after the boot that holds no variable at all, since a booted firmware
always writes some. A changed variable passes only when it is one of the exact
(vendor GUID, name) pairs the firmware writes on its own:

- the variable error flag, the iSCSI attempt order and `Attempt N`, memory type
  statistics, the DHCPv6 client id and the monotonic counter;
- the per-NIC IPv4 and IPv6 records, named for the address of the NIC itself
  (`--nic-mac`);
- the boot manager `Boot####`, `BootOrder`, `Key####`, `ConIn`, `ConOut`,
  `ErrOut`, `Lang`, `PlatformLang` and `Timeout`.

`BootNext` is not allowed: it picks the next boot, and the firmware only ever
deletes it.

A verdict names the boot it fell on, `main` or `settle`, and a write by the
first boot shows under both. `scripts/amnesic_boot_check_selftest.sh` puts the
check to a stand-in machine (`scripts/amnesic_standin.py`, the `disk.prepare` of nonos-qemu and `disk.vars_store`, and a variable store a real first boot
left, `scripts/testdata/ovmf-vars-first-boot.fd.gz`, under this flake OVMF):
no write passes; a write to the partition, the disk or the variable store by
the first boot fails under both names; one by the second boot fails under its
own. Mutants: the first boot not judged, the second on a fresh machine, the
store never kept. Each is caught. Run it inside `nix develop`.

The serial log of each boot must show the disk driver up and the store answered
from the loader copy of this disk (`[STORE] the loader copy of the
store`), or the run is a gap. An idle amnesic boot reads nothing from the disk
itself, because the copy answers every read, and keeps no disk until a write
asks for one. So the check shows that the disk is reachable, not that it was
read: a write would select it through the driver the log shows, and the byte
comparison catches it. Exit 0 pass, 1 a byte, file or foreign variable
changed, 2 a gap.

`tools/nonos-efi-vars --self-test` builds stores for each rule:

- a firmware first boot and a later one, both passing;
- a NONOS-named and an unknown variable, both failing;
- a near name, the record of another NIC, `Attempt 0` and `BootNext`, all failing;
- another volume type, another store format, an unhealthy store and an empty
  after-store, all unreadable.

Five mutants are each caught: the volume type unchecked, `BootNext` allowed,
the record of any NIC allowed, an empty after-store judged, and the store health
unchecked. The flake `static-abi` check runs the self-test.
