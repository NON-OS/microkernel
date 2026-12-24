// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

//! The bring-up: the device claimed, its registers mapped, the legacy or
//! modern transport set up, the queues given DMA, and the station address
//! set.

mod claim;
mod config;
mod dma;
mod dma_set;
mod driver;
mod grant;
mod irq;
mod legacy;
mod link;
mod link_said;
mod modern;
mod pci;
mod queues;
mod registers;
mod sequence;
mod stage;
mod station;

pub use driver::Driver;
pub use link_said::{Link, LinkSaid};
pub use sequence::run;
