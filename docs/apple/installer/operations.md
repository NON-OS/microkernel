# nonos-install-mac: operations

This page is for someone building, testing or changing the installer: how
to build each build, how the tests hold its decisions without a Mac, and
which of its behaviours are confirmed on the reference M5 and which are
not yet. Paths are under `tools/nonos-install-mac/`.

## Building

The installer builds on macOS for the Mac it runs on. A build names the
keys `boot.bin` is checked against, and stops without them
([`build.rs:44`](../../../tools/nonos-install-mac/build.rs#L44 "ed")):

    # Release: the release keys
    NONOS_TRUST_ANCHOR_PUBKEY=<ed25519.pub> NONOS_MLDSA65_PUBKEY=<mldsa65.pub> \
        cargo build --release

    # Development: also takes --dev-trust <dir>, and says so in red
    NONOS_TRUST_ANCHOR_PUBKEY=<ed25519.pub> NONOS_MLDSA65_PUBKEY=<mldsa65.pub> \
        cargo build --release --features dev-trust

The partition build also needs `RUSTFLAGS="--cfg release_partition_reviewed"`,
given only once its code is signed off; without it, debug and release
builds with `--features partition` stop at compile time ([`main.rs:59`](../../../tools/nonos-install-mac/src/main.rs#L59 "release_partition_reviewed")).
The release binary built without the feature contains no
`resizeContainer`, `eraseVolume` or `addPartition` string.

## Testing

Every decision that names a disk is made in code that runs on any host,
against a recorded Mac ([`Recorded`](../../../tools/nonos-install-mac/src/tests/fixture.rs#L221 "Recorded")), which answers
each `diskutil` and `tmutil` command as the Mac did:

    cargo test                       # the build without partition
    cargo test --features partition  # with it; tests need no sign-off flag

Both run in CI as the lanes `tools/nonos-install-mac` and
`tools/nonos-install-mac+partition` ([`test-lanes.json`](../../../tools/nix/test-lanes.json)).

The recorded Mac models what matters to the decisions, each checked by the
tests that use it:

- An Apple M5 Mac as recorded (`tools/nonos-install-mac/src/tests/fixtures/m5/`,
  [`m5_tests.rs:21`](../../../tools/nonos-install-mac/src/tests/m5_tests.rs#L21 "the_recordings_read_as_they_are")): `diskutil apfs
  list`, `apfs listVolumeGroups`, `list` and `info /`, with UUIDs replaced
  by stable values and its own volume names replaced by generic
  ones. The macOS root is its System volume sealed snapshot.
- On the M5, a volume named `NONOS-DECOY` and a user volume in the macOS
  container, in no group, which no command may touch ([`m5_tests.rs:5`](../../../tools/nonos-install-mac/src/tests/m5_tests.rs#L5 "NONOS"));
  and a decoy `NONOS - Data` inside the own group of macOS
  ([`uninstall_tests.rs:3`](../../../tools/nonos-install-mac/src/tests/uninstall_tests.rs#L3 "decoy")).
- `diskutil` renumbering a disk slices on every add and erase, and a
  store that grows back only to its original neighbour.
- The macOS root links (`/var`, `/tmp`, `/etc`), through which no path is
  read or written, as the real walk refuses them. A test walks a model
  root with `var -> private/var` through `files_at.rs` itself
  ([`files_tests.rs:127`](../../../tools/nonos-install-mac/src/tests/files_tests.rs#L127 "symlink")).
- Failures on request: an `addVolume` that fails having made the volume,
  a resize or `addPartition` that fails, writes that fail after a count,
  a partition list that fails once after an add.

`recovery.sh` is run by `/bin/sh` in [`recovery_tests.rs`](../../../tools/nonos-install-mac/src/tests/recovery_tests.rs#L6 "diskutil") against stand-in
`diskutil`, `bputil`, `kmutil` and SHA-256 tools, on a `PATH` holding only
these and a few text tools of the host, including a system volume that moves between `bputil` and
`kmutil`.

## Recording another machine

On the machine, in macOS:

    diskutil apfs list -plist > apfs-list.plist
    diskutil apfs listVolumeGroups -plist > apfs-volume-groups.plist
    diskutil list -plist > disk-list.plist
    diskutil info -plist / > info-root.plist

Replace every UUID with a stable value and every volume name the user
chose with a generic one before the files enter the repository, then add a
constructor beside `Recorded::m5()`.

## Confirmed on the M5, and not yet

| Behaviour | State |
|---|---|
| The decisions above, on the recorded `diskutil` output of the M5 | Shown by the tests |
| `prepare`, `stage`, `recovery.sh` and `uninstall` on the machine | Not yet shown whole; iBoot refusing a raw boot object was seen on the M5 on 10 Dec 2026 ([`macho.rs:4`](../../../tools/nonos-install-mac/src/macho.rs#L4 "selected")); the A1 run ([../install-a1-dev.md](../install-a1-dev.md)) shows them |
| The prompts recoveryOS shows on the M5 | Not yet shown; seen at the A1 run |
| `/private/var/db/nonos-install` made on the machine | Not yet shown; the log of the A1 run shows it |
| The startup picker and `iSCPreboot` after `uninstall` | Not yet shown |
| `diskutil list` giving a disk partitions in on-disk order | Not yet shown on the M5; `flow_unpartition.rs` depends on it |
| `bputil -d` exact fields on the M5 | Recorded from macOS ([../macos-intact.md](../macos-intact.md)); from recoveryOS, at the A1 run. `recovery.sh` matches `: Paired` and `one true recoveryOS`, as the installer of Asahi does |
