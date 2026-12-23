// NONOS Operating System (AGPL-3.0-or-later)
//! The link bring-up of a port, mounted from the driver files: the device
//! signature, an established link, and ready.

#[path = "../../../../capsule_driver_ahci/src/engine/link/disk_sig.rs"]
pub mod disk_sig;
#[path = "../../../../capsule_driver_ahci/src/engine/link/established.rs"]
pub mod established;
#[path = "../../../../capsule_driver_ahci/src/engine/link/ready.rs"]
pub mod ready;
// The COMRESET a stuck port's recovery falls back to, and bring-up's.
#[path = "../../../../capsule_driver_ahci/src/engine/link/bring_up.rs"]
mod bring_up;
pub(crate) use bring_up::link_up;
pub(crate) use disk_sig::is_ata_disk;
