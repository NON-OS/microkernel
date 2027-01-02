// NONOS Operating System (AGPL-3.0-or-later)
//! The decisions of the installer on recorded diskutil output, run on any host.

mod adopt_m5_tests;
mod adopt_tests;
mod area_tests;
mod disks_tests;
mod dropped_tests;
mod files_tests;
mod firmware_made;
mod first_record_tests;
mod fixture;
mod flow_tests;
mod gone_tests;
mod hints_tests;
mod hooked;
#[cfg(feature = "partition")]
mod layout_tests;
mod m5_tests;
mod mac_tests;
mod macho_edges_tests;
mod macho_tests;
#[cfg(feature = "partition")]
mod partition_disks_tests;
#[cfg(feature = "partition")]
mod partition_records_tests;
#[cfg(feature = "partition")]
mod partition_tests;
#[cfg(feature = "partition")]
mod preflight_tests;
mod prepare_edges_tests;
mod records_tests;
mod recovery_mount_tests;
mod recovery_tests;
mod refusals_tests;
#[cfg(feature = "partition")]
mod restore_edges_tests;
mod root_tests;
mod stage_edges_tests;
#[cfg(feature = "partition")]
mod steps_partition_tests;
mod steps_tests;
mod trackpad_tests;
mod uninstall_tests;
#[cfg(feature = "partition")]
mod unpartition_tests;
#[cfg(feature = "partition")]
mod unrecorded_tests;
mod unsaid_tests;
mod verify_tests;
