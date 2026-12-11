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

//! Apple silicon: the AIC and the FIQ sources each core has of its own.
//!
//! `aic`, `aic_layout` and `fiq_sources` only compute and are tested on the
//! host (userland/apple_proofs); `window` and `sysregs` are where they meet
//! the machine.

pub mod aic;
pub mod aic_layout;
pub mod fiq_sources;
pub mod rtkit;
pub mod rtkit_boot;
pub mod rtkit_endpoints;
pub mod rtkit_out;
pub mod rtkit_system;
pub mod sysregs;
pub mod window;
