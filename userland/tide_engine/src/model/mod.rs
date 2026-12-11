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
//! What a model is to the engine: its shape from the GGUF metadata, and for
//! every layer the tensors it reads and the span of the file they occupy.

mod arch;
mod config;
mod config_read;
mod experts;
mod experts_read;
mod layer;
mod layer_read;
mod mla_read;
mod model_refs;
mod ranges;
mod refs;
mod rotary;
mod skip;
mod store;

pub use arch::{Arch, Experts, RopeStyle};
pub use config::{Config, MAX_HEAD_DIM};
pub use layer::{Attn, Expand, Ffn, LayerRefs};
pub use model_refs::ModelRefs;
pub use ranges::ranges;
pub use refs::TensorRef;
pub use rotary::{angle as rotary_angle, Yarn};
pub use skip::{self_draft_sha256, skipping, SkipError};
pub use store::{Resident, Store};
