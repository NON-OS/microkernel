// NONOS Operating System (AGPL-3.0-or-later)
//! What is left of the place of NONOS in the boot once its volume group is gone,
//! said to the owner at uninstall. The startup picker offers the volume
//! groups that hold a bootable system, so it stops offering NONOS when the
//! group goes. The boot policy recoveryOS made for NONOS (its LocalPolicy,
//! which the Secure Enclave signed, in the iSC partition preboot volume
//! under the UUID of the group) is Apple to manage: the installer does not
//! write the iSC partition, and the policy names a group that no longer
//! exists, so no boot reads it. the policy of macOS was never changed.

use crate::mac::Mac;

/// Where recoveryOS keeps the boot policy of the install whose volume
/// group is `group`, as macOS mounts the preboot volume of the iSC partition.
pub fn policy_folder(group: &str) -> String {
    format!("/System/Volumes/iSCPreboot/{group}")
}

/// Tell the owner, once `group` has been removed, what became of NONOS
/// picker entry and boot policy, and how to see that macOS is unchanged.
pub fn after_removal<M: Mac>(mac: &mut M, group: &str) {
    mac.log(&format!(
        "the startup picker no longer offers NONOS: it lists volume groups, and {group} is gone"
    ));
    mac.log(&format!(
        "NONOS's boot policy stays in {}: it names the removed group, so no boot reads it; \
         it is Apple's iSC partition, which the installer does not write",
        policy_folder(group)
    ));
    mac.log("macOS's own boot policy was never changed; see it with: bputil -d");
    mac.log(
        "if Startup Disk was ever set to NONOS, set it back: System Settings, General, \
         Startup Disk, Macintosh HD",
    );
}
