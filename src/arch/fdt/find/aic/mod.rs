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

//! Apple's interrupt controller, the AIC, as Linux's bindings name it
//! (Documentation/devicetree/bindings/interrupt-controller/apple,aic.yaml and
//! apple,aic2.yaml). Every AIC lists its SoC's own name first and a generic
//! one last, and only the generic one is matched here, so a SoC the bindings
//! do not list yet is still recognised by the revision it declares.

mod compatible;
mod find;
mod info;

pub(in crate::arch::fdt::find) use compatible::NEEDLES;
pub use find::find;
pub use info::{AicInfo, AicVersion};
