# Checking the security claims yourself: An amnesic boot writes nothing

Part of [Checking the security claims yourself](checking-the-claims.md).

## An amnesic boot writes nothing

Every boot is amnesic until first-boot setup records the choice to keep data. On
such a boot the file store refuses to keep a file with `EACCES`
([`require_persistent`](../../userland/capsule_vfs/src/server/handlers/persist_gate.rs#L36-L47 "require_persistent")),
and writes `[VFS] refused persist: amnesic boot (pid N)` through `mk_debug` the
first time each program is refused, then counts that program's refusals
([`refused`](../../userland/capsule_vfs/src/server/handlers/persist_said.rs#L50-L70 "refused")).
A write of all zeros, an empty one included, is taken only as a withdrawal
([`keep`](../../userland/capsule_vfs/src/server/handlers/persist_rule.rs#L35-L43 "keep")): it
wipes a record the disk already holds, at the length of that record, and a name
the disk does not hold is never added
([`withdraw`](../../userland/capsule_vfs/src/blk/store_withdraw.rs#L31-L44 "withdraw")). A
replacement zeroes the extent the old record leaves
([`userland/capsule_vfs/src/blk/store_replace.rs:55`](../../userland/capsule_vfs/src/blk/store_replace.rs#L55 "replace"),
[`userland/capsule_vfs/src/blk/store_replace.rs:78`](../../userland/capsule_vfs/src/blk/store_replace.rs#L78 "write_payload")). Removing
a store entry is refused
([`store_remove`](../../userland/capsule_vfs/src/server/handlers/store_remove.rs#L32-L34 "may_persist"))
and an uninstall drops only the RAM copy on such a boot
([`drop_artifact`](../../userland/capsule_vfs/src/server/handlers/store_uninstall.rs#L53-L56 "may_persist")).
Host-tested:
[`tests_withdraw.rs`](../../userland/fs_proofs/src/vfs_disk/tests_withdraw.rs#L41 "zeros_under_a_name_the_disk_does_not_hold_write_nothing")
holds the disk sector for sector unchanged for zeros and
[an empty payload](../../userland/fs_proofs/src/vfs_disk/tests_withdraw.rs#L57 "an_empty_file_under_a_new_name_writes_nothing")
under a new name, and
[`vfs_persist_rule_tests.rs`](../../userland/fs_proofs/src/vfs_persist_rule_tests.rs#L40 "an_amnesic_boot_takes_zeros_and_an_empty_payload_only_as_a_withdrawal")
walks the rule; both are caught by a mutant restoring the old append
(2026-10-24).

## Parts

- [The store table check, `tools/nonos-amnesic-check`](checking-the-claims-an-amnesic-boot-store-table.md)
- [The boot check, `scripts/amnesic_boot_check.sh`](checking-the-claims-an-amnesic-boot-boot-check.md)
