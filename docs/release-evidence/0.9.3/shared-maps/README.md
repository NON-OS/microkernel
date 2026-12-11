# A stored file mapped shared, as LMDB maps one

- **Problem:** a Monero wallet printed "Failed to initialize ring database: privacy enhancing features will be inactive" on the sealed 0.9.3 image. Its ring database is LMDB, which maps its files MAP_SHARED, and the Linux personality answered every shared file map with ENOSYS.
- **Run:** `tools/nonos-dev-image --profile standard` with the shared-maps change and throwaway keys, QEMU (TCG), 4 vCPUs, the Intel IOMMU lane, a fresh disk, setup to the desktop, then the Terminal. A perl one-liner calls the syscalls by number: mmap 9, munmap 11, msync 26, pread64 17, pwrite64 18, read 0.

## What the program got

| Line | What it shows |
|---|---|
| `P ro ok` | an 8 KiB file mapped PROT_READ, MAP_SHARED over 16 KiB, as LMDB maps `data.mdb`: served (0.9.3 before: ENOSYS) |
| `P seen HELLO BEYOND` | a pwrite at 100, and one at 9000, past the end of the file, read back through the map at once, as LMDB reads its own writes |
| `P over refused Function not implemented` | a writable map of a range a read map already holds is refused: one writer per file range, the rule every other guarantee rests on |
| `P rw ok` | the read map unmapped, a PROT_READ\|PROT_WRITE MAP_SHARED map, as LMDB maps `lock.mdb` |
| `P read WORLD` | bytes put into the writable map (by a read from a pipe) seen by a pread of the file: the change of the map was written back before the read |
| `P msync 0 unmap 0` | msync with MS_SYNC and munmap answer 0 |
| `P exec refused Permission denied` | a PROT_READ\|PROT_EXEC shared map of the file is refused: a file that can change after it is proved never runs (W^X) |
| `[LINUX] process 2 exited, status 0` | the run ended cleanly |

A second run of perl, a new process, reads the file:
`P next_run HELLO WORLD BEYOND size 9006`. Every write, through the file and
through the map, reached the store and outlived the process that made it.

## The serial log

- 0 `[LOCK]` lines; no trap, panic or `panicked` line.
- None of the words of the program (HELLO, WORLD, BEYOND) is on the serial line.

## Not shown

- Monero itself, which sets its ring database in one run and reads it in the next (`tools/nonos_boot_lanes/monero.steps`); it needs a network for the install.
- The host proofs are in `capsule_linux_proofs` (`tests/shared_maps`, 28 tests including a model of three processes on two files checked against a Linux page cache, and `tests/whole`).

