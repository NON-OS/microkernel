// NONOS Operating System (AGPL-3.0-or-later)

//! The firmware download on real hardware: the embedded image, its DMA
//! regions mapped below 4 GiB, the load driven, and its steps reported.

mod image;
mod load;
mod map;
mod say;

pub use load::{load, FwLoadError};
pub(crate) use map::map_dma32;
