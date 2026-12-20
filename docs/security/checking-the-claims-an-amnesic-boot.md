# Checking the security claims yourself: An amnesic boot writes nothing

Part of [Checking the security claims yourself](checking-the-claims.md).

## An amnesic boot writes nothing

Every boot is amnesic until first-boot setup records the choice to keep data. On
such a boot the file store refuses to keep a file with `EACCES` and writes
`[VFS] refused persist: amnesic boot` through `mk_debug`. A write of all zeros,
an empty one included, is taken only as a withdrawal (`keep`,
`userland/capsule_vfs/src/server/handlers/persist_rule.rs`): it replaces a
record the disk already holds, at the length of that record, and a name the disk
does not hold is never added (`withdraw`,
`userland/capsule_vfs/src/blk/store_withdraw.rs`). The replacement zeroes the
extent the old record leaves (`userland/capsule_vfs/src/blk/store_replace.rs`). Removing a store entry is refused
and an uninstall drops only the RAM copy on such a boot (`store_remove.rs`,
`store_uninstall.rs` in the same directory). Host-tested:
`userland/fs_proofs/src/vfs_disk/tests_withdraw.rs` holds the disk sector for
sector unchanged for zeros and an empty payload under a new name, and
`userland/fs_proofs/src/vfs_persist_rule_tests.rs` walks the rule; both are
caught by a mutant restoring the old append (2026-10-24).

## Parts

- [The store table check, `tools/nonos-amnesic-check`](checking-the-claims-an-amnesic-boot-store-table.md)
- [The boot check, `scripts/amnesic_boot_check.sh`](checking-the-claims-an-amnesic-boot-boot-check.md)
