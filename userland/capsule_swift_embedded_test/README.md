# capsule_swift_embedded_test

The development capsule `swift-embedded-test`: the executable tests of
`test/embedded` of the pinned Swift source that
[`userland/nonos_swift/suite/cases.txt`](../nonos_swift/suite/cases.txt)
runs, compiled ahead as Embedded Swift and linked with the NONOS C library
into one program, run one build of a test a case. This page is for someone putting
the capsule on an image or reading its records; the program itself is
described in [`userland/nonos_swift`](../nonos_swift/README.md).

## What it is

- A prebuilt program, `target/upstream-swift-embedded-test/bin/swift-embedded-test`,
  made by `userland/nonos_swift/build.sh` (the make build of
  [`Capsule.mk`](Capsule.mk)) or by
  [`tools/nix/swift-embedded-test.nix`](../../tools/nix/swift-embedded-test.nix).
- `CAPSULE_DEV_ONLY`: only a development seal signs it, and no release
  image carries it ([`tools/nix/config.nix`](../../tools/nix/config.nix)
  refuses the feature `nonos-capsule-swift-embedded-test` outside a
  development image).
- Capabilities: CoreExec, IPC, Memory and FileSystem, as the runner writes
  the output of each case and its place under `/tmp`; Debug as an optional
  capability, so its records reach the serial console. No network.
- Ports: service 5276, reply 5277.

## Running it

From the Terminal of a development image built with the feature:

- `swift-embedded-test` runs every case from the first;
- `swift-embedded-test N` runs from case N;
- `swift-embedded-test resume` goes on from the place the last run left.

Records: `SKIP NAME: REASON` for each skip line, `RUN N NAME`, then
`PASS NAME` or `FAIL NAME (WHY)`; `CRASH NAME` on a resume for a case that
ended the process; `BATCH` where a batch stops; and a final
`SUMMARY total T pass P fail F crash C timeout 0 skip S`.

## Expected result

The Linux reference of the same objects is
`SUMMARY total 141 pass 75 fail 0 crash 0 timeout 0 skip 66`
([`userland/nonos_swift/test/swift-embedded-test.expected`](../nonos_swift/test/swift-embedded-test.expected)).
The booted run is driven by
[`userland/nonos_swift/test/swift-embedded-test.steps`](../nonos_swift/test/swift-embedded-test.steps)
and compared with `python3 -m nonos_libc_compare LINUX_LOG SERIAL_LOG
--suite swift`. No booted run has been recorded.
