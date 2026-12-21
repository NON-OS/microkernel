// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.

//! The broker half of a bring-up: claim, PCI command, register mapping,
//! interrupt, DMA grants, and giving them back when an attempt fails.

mod announce;
mod claim;
pub mod command;
mod give_back;
mod grants;
mod irq;
mod irq_plan;
mod mmio;
mod sequence;

pub use announce::announce;
pub use give_back::give_back;
pub use grants::Grants;
pub use sequence::run;
