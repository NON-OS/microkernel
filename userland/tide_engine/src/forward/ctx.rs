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
//! What every step of the forward pass reads: the workers and the kernels
//! they run, where the weights are, and the model shape and tensors.

use crate::kernels::Kernels;
use crate::model::{Config, ModelRefs, Store};
use crate::pool::Pool;

#[derive(Clone, Copy)]
pub struct Ctx<'a> {
    pub pool: &'a dyn Pool,
    /// The CPU class every dot product runs on.
    pub kernels: &'a Kernels,
    pub store: &'a dyn Store,
    pub cfg: &'a Config,
    pub refs: &'a ModelRefs,
}
