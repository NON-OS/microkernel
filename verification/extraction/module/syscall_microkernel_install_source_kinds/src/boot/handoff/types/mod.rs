// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/boot/handoff/types/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/boot/handoff/types/boot_evidence.rs"]
pub mod boot_evidence;

#[path = "../../../../../../../../src/boot/handoff/types/boot_media.rs"]
pub mod boot_media;

#[path = "../../../../../../../../src/boot/handoff/types/floor_approval.rs"]
pub mod floor_approval;

pub use boot_evidence::{MODULE_KIND_BOOT_ROOT_RECORD, MODULE_KIND_BOOT_TRAILER, MODULE_KIND_DISK_MIRROR, MODULE_KIND_LOADER_IMAGE, MODULE_KIND_STORE, MODULE_KIND_TCG_LOG, STORE_FROM_BOOT_DISK};
pub use boot_media::{BootMedia, BOOT_MEDIA_LEN, BOOT_MEDIA_USB, MODULE_KIND_BOOT_MEDIA};
pub use floor_approval::{floor_approval_shaped, MODULE_KIND_FLOOR_APPROVAL};
