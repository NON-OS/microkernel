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

//! Proofs for agent_forge. `script` is the engine the proofs drive the
//! forge with, `tiny_vocab` a tiny model Tide runs, `project` the small projects they build, and `scratch` the
//! folders they build them in.

pub mod nevl_read;
pub mod project;
pub mod scratch;
pub mod script;
pub mod sha256;
pub mod tide_reference;
pub mod tiny_vocab;

// The engine proofs' tiny model and what it is built with. They are the Tide
// the files of the engine, included whole: what only its own tests use is unused here.
#[path = "../../tide_engine_proofs/src/build.rs"]
mod build;
#[path = "../../tide_engine_proofs/src/quants.rs"]
mod quants;
#[path = "../../tide_engine_proofs/src/rng.rs"]
mod rng;
#[path = "../../tide_engine_proofs/src/tiny.rs"]
mod tiny;
#[path = "../../tide_engine_proofs/src/tiny_ds.rs"]
mod tiny_ds;
#[path = "../../tide_engine_proofs/src/tiny_layer.rs"]
mod tiny_layer;

// The tests that run in the forge's box are Linux's alone: the box is built of
// Linux namespaces (agent_forge::jail). Elsewhere they are left out, and the
// fixtures only they use go unused there.
#[cfg(test)]
#[cfg_attr(not(target_os = "linux"), allow(dead_code, unused_imports))]
mod tests;
