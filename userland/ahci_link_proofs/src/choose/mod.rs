// NONOS Operating System (AGPL-3.0-or-later)
//! How the driver picks the controller to serve, mounted from its own files.

#[path = "../../../capsule_driver_ahci/src/choose/candidate.rs"]
pub mod candidate;
#[path = "../../../capsule_driver_ahci/src/choose/layout.rs"]
pub mod layout;
#[path = "../../../capsule_driver_ahci/src/choose/pick.rs"]
pub mod pick;

pub use candidate::Candidate;
pub use pick::choose;
