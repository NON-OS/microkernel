# nonos-data/toolchains

`records.bin` holds one 80-byte record for every toolchain bundle the image
ships in its tools partition: the name, the root, the body length and the
table length, sorted by name. It is empty while no bundle ships.

The packer writes it (`nonos_toolchain records`, in `tools/nonos_toolchain`).
The kernel build checks it with the same parser
([`build_toolchain_records.rs:38`](../../build_toolchain_records.rs#L38 "parse_records"))
and keeps it whole; a bundle whose root is not here is never served.

It sits beside the sealed trust set, not in it, so a toolchain change needs
no reseal. A release build refuses a records file named in
`NONOS_TOOLCHAIN_RECORDS`
([`build_baked_trust_rule.rs:22`](../../build_baked_trust_rule.rs#L22 "TEST_TRUST"))
and publishes this one with its roots
([`nonos-verify/src/release.rs:22`](../../nonos-verify/src/release.rs#L22 "ROOTS")).

A development image whose kernel names a test runner with a pack too large
for the store (java-test, r-test) bakes other records: the Nix build of its
kernel packs those packs and names its own records file in
`NONOS_TOOLCHAIN_RECORDS`, and the seal lays the region only when its
bundles have exactly those records (`tools/nonos_seal/test_region.py`).
This file stays empty for them.

The format and the trust it carries are
[ADR 0024](../../adr/0024-toolchains-in-a-verified-region.md).
