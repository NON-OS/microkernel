// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/kernel_core/surface_registry/` this crate reaches, each included by #[path].

#[path = "../../../../../../../src/kernel_core/surface_registry/handle.rs"]
pub mod handle;

#[path = "../../../../../../../src/kernel_core/surface_registry/types.rs"]
pub mod types;

pub use types::{InputEvent, RegistryError, SurfaceDescriptor, SurfaceFormat, SurfaceHandle, SurfaceSid, MAX_PAGES_PER_SURFACE, PIXEL_BYTES};
