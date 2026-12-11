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
//! Proofs for tide_engine. `build` writes GGUF files and quant blocks;
//! `tiny` makes a whole model from them with seeded weights.

#![cfg(test)]

mod build;
mod cpu;
mod host;
mod host_state;
mod memory;
mod quants;
mod quants_q5;
mod rng;
mod tests;
mod tiny;
mod tiny_ds;
mod tiny_ds3;
mod tiny_layer;
