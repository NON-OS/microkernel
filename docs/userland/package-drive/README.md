# Package drive

A package drive is a read-only image on a drive of its own: a toolchain, or a
set of model files, too large for the package store the vfs loads whole
(16 MiB, `userland/linux_guests/Guests.mk`). A reader checks every 64 KiB it
reads against a BLAKE3 tree whose root the header of the drive carries. These pages
are for someone packing a drive, reading one, or changing the format.

| Page | What it answers |
|---|---|
| [overview.md](overview.md) | What a package drive is, what uses it, and what is built today |
| [design.md](design.md) | The image layout, the digest tree, and how a read is checked |
| [interfaces.md](interfaces.md) | The crate types and calls, and the command line of the packing tool |
| [operations.md](operations.md) | How to pack, test and measure a drive, with the current figures |
