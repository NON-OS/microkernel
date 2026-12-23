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

//! Device-tree interrupt decoding: interrupt-parent lookup, the `Specifier`
//! type and the specifiers of the GIC (`gic_intid`, `gic_edge`) and of the
//! Apple AIC (`aic_irq`).

mod aic;
mod gic;
mod parent;
mod specifier;

pub use aic::{aic_irq, AicIrq};
pub use gic::{gic_edge, gic_intid};
pub use specifier::Specifier;
