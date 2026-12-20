# Privacy guarantees

What NONOS promises about leaving no trace and leaking nothing. Each promise names its proof and is marked at the level the proof reaches:

- **booted**: shown on a booted image, with the command and its output named;
- **host-tested**: a test runs the real source on a build machine, and a mutant that removes the control is caught;
- **design**: the code is written to hold it, and no test checks it yet.

No claim is rounded up. Where a promise does not hold, this page says so and names the open work.

The network and amnesic rows marked 2026-10-25 refer to the image §7 names for that day, built with the privacy and power-off changes together. The other booted rows refer to the development twin of the `standard` profile built from the tree under test, sealed with throwaway keys (`tools/nonos-dev-image --profile standard`, image sha256 `e1b3cff8…5cd011288`). It carries the shipped feature set, with path-only attestation and the development loader. Like `standard`, it has no capsule serial output (see [the feature inventory](../build/feature-inventory.md)). Section 7 says how it was booted, and what the boots did and did not exercise.

## Parts

- [1 to 3: persistence, the RAM wipe and the network](privacy-guarantees-traces.md)
- [4 to 6: identifiers, keys and capabilities](privacy-guarantees-identity.md)
- [7: booted evidence](privacy-guarantees-evidence.md)
