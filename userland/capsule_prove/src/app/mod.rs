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

//! The half that calls the kernel: memory, files, the TPM's three calls, the
//! prover and the window that shows each step.

mod device;
mod errno;
pub(crate) mod files;
mod floor;
mod flow;
mod manifest;
mod memory;
mod paint;
mod proving;
mod registry;
mod start;
mod state;
mod store;
mod text;
pub(crate) mod tpm;
mod window;

pub use memory::{claim, Memory};
pub use window::Prove;
