# nonos-install-mac

The NONOS installer for Apple silicon, run with `sudo` from the macOS the
Mac already has. It adds a NONOS volume beside macOS and stages a verified
release boot object on it.

```
sudo nonos-install-mac prepare [--go-on-without-backup]
sudo nonos-install-mac stage --from <release URL or directory> --sha256 <boot.bin SHA-256> [--trackpad-firmware]
sudo nonos-install-mac verify --from <release URL or directory> --sha256 <boot.bin SHA-256>
sudo nonos-install-mac partition        (the partition build only)
sudo nonos-install-mac uninstall [--adopt-user-record]
```

`prepare` adds the volume; macOS is then installed onto it. `stage` checks
the release `boot.bin` against the given SHA-256 and the release keys, and
writes it with the recoveryOS script. With `--trackpad-firmware` it also
takes the trackpad firmware from the macOS running, which it only reads
([firmware](../../docs/apple/firmware.md)). `verify` runs the same checks and
writes nothing. `uninstall` deletes the NONOS volumes. A release is fetched
over https only. Every step is logged to the terminal and to
`Library/Logs/nonos-install-mac.log` in the home of the invoking user.

## Build and test

```
cd tools/nonos-install-mac
cargo build --release                       # on macOS
cargo test                                  # the build without partition
cargo test --features partition             # with it
```

The tests drive every flow through a recorded Mac (`src/tests`), which answers
each `diskutil` and `tmutil` command as a real Apple M5 Mac did. The CI lanes
are `tools/nonos-install-mac` and `tools/nonos-install-mac+partition`.

## Limits

Shrinking macOS container, and erasing and growing it back, exist only in
the `partition` build. A release partition build also needs
`RUSTFLAGS="--cfg release_partition_reviewed"`. A build without the feature
carries no code that resizes or erases anything. `--dev-trust DIR`, keys
from a directory in place of the release keys, exists only in a build with
the `dev-trust` feature and prints a banner when used.

See [docs/apple/installer](../../docs/apple/installer/README.md): overview,
design, interfaces and operations.
