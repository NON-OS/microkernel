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

//! Host proofs for the GPT reader of the kernel block layer: which table a
//! disk names, from its first two sectors, its last and the arrays they
//! point at, and where NONOS keeps its store, plan and data on it. Every
//! file of `src/hardware/block_device/gpt` but `window.rs` is mounted as
//! shipped at the kernel path, and so is `identify.rs`, which says whether a
//! disk is the NONOS disk, with what it asks. Everything is built
//! for the tests and the fuzz targets alone; a plain build of the library
//! holds nothing.

extern crate alloc;

#[cfg(test)]
use apple_proofs::apple;

// The model machine of apple_proofs, which has it for its own tests alone.
#[cfg(test)]
#[path = "../../apple_proofs/src/ans_model.rs"]
mod ans_model;
#[cfg(test)]
#[path = "../../apple_proofs/src/ans_model_iop.rs"]
mod ans_model_iop;
#[cfg(test)]
#[path = "../../apple_proofs/src/ans_model_port.rs"]
mod ans_model_port;
#[cfg(test)]
#[path = "../../apple_proofs/src/ans_model_run.rs"]
mod ans_model_run;
#[cfg(any(test, fuzzing))]
pub mod check;
#[cfg(any(test, fuzzing))]
pub mod hardware;

#[cfg(test)]
mod tests;
