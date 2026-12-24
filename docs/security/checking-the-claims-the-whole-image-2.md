# Checking the security claims yourself: The whole-image report and the authority map, continued

Part of [Checking the security claims yourself](checking-the-claims.md).

## The whole-image report and the authority map, continued

It reads each mask from `CAPSULE_REQUIRED_CAPS` in the capsule `Capsule.mk`,
and marks a capsule `[not attested]` when its certificate, manifest or trailer
in the trust set is missing or empty (`Capsule`,
[`tools/system_map_capsule.py:24-62`](../../tools/system_map_capsule.py#L24-L62 "Capsule")). Its tables count a capsule only when its
binary is built under `userland/<capsule>/target/x86_64-nonos-user/release/`;
`--tsv` lists every `Capsule.mk`, built or not. It does not decode the signed
manifest the spawn gate checks, so it shows the mask the build declares. It
names 51 of the 52 capabilities, bits 0 to 50 (`CAPABILITIES`, [`tools/system_map_consts.py:33-52`](../../tools/system_map_consts.py#L33-L52 "CAPABILITIES")),
and prints the bits it does not name, `Enrol`, bit 51
([`src/capabilities/types/defs.rs:101`](../../src/capabilities/types/defs.rs#L101 "Enrol = 1 << 51")),
as `bit:0x` and their value in hex ([`tools/system_map_out.py:67`](../../tools/system_map_out.py#L67 "bit:0x")).
It is a report, not a gate: it exits 0 whenever it finds a `Capsule.mk` (`main`,
[`tools/nonos_system_map.py:41-67`](../../tools/nonos_system_map.py#L41-L67 "main")).
