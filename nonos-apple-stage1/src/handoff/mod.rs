// NONOS Operating System (AGPL-3.0-or-later)
//! The boot handoff record of the kernel, from the source of the kernel
//! (src/boot/handoff/types), so what stage 1 writes is what the kernel reads,
//! field for field and with the layout checks of the kernel (layout.rs).
//! Stage 1 fills only some fields; the rest of each file goes unused here.
#![allow(dead_code, unused_imports, clippy::module_inception, clippy::derivable_impls)]

#[path = "../../../src/boot/handoff/types/boot_evidence.rs"]
mod boot_evidence;
#[path = "../../../src/boot/handoff/types/constants.rs"]
mod constants;
#[path = "../../../src/boot/handoff/types/dma.rs"]
mod dma;
#[path = "../../../src/boot/handoff/types/firmware.rs"]
mod firmware;
#[path = "../../../src/boot/handoff/types/flag_names.rs"]
mod flag_names;
#[path = "../../../src/boot/handoff/types/framebuffer.rs"]
mod framebuffer;
#[path = "../../../src/boot/handoff/types/handoff.rs"]
mod handoff;
#[path = "../../../src/boot/handoff/types/info.rs"]
mod info;
#[path = "../../../src/boot/handoff/types/layout.rs"]
mod layout;
#[path = "../../../src/boot/handoff/types/loader_measurement.rs"]
mod loader_measurement;
#[path = "../../../src/boot/handoff/types/map_window.rs"]
mod map_window;
#[path = "../../../src/boot/handoff/types/memory.rs"]
mod memory;
#[path = "../../../src/boot/handoff/types/memory_read.rs"]
mod memory_read;
#[path = "../../../src/boot/handoff/types/security.rs"]
mod security;

pub use boot_evidence::{MODULE_KIND_BOOT_ROOT_RECORD, MODULE_KIND_BOOT_TRAILER};
pub use constants::{flags, pixel_format};
pub use dma::{DmaHandoff, DmaMaster};
pub use firmware::FirmwareHandoff;
pub use framebuffer::FramebufferInfo;
pub use handoff::BootHandoffV1;
pub use info::{AcpiInfo, Module, Modules, SmbiosInfo, Timing};
pub use loader_measurement::MODULE_KIND_LOADER_MEASUREMENT;
pub use memory::{MemoryMap, MemoryMapEntry};
pub use security::{AttestPolicy, Measurements, RngSeed, ZkAttestation};
