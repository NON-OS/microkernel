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

// NONOS std PAL: OS error decoding. NONOS keeps no ambient errno: a call
// answers its failure as a negative Linux errno, and the PAL makes an
// io::Error of it with that errno as its raw OS error, which is decoded
// and worded here as the unix std of Linux decodes and words it.

mod kind;
mod raw;
mod text;

pub use kind::{decode_error_kind, is_interrupted};
pub use raw::{errno, RawOsError};
pub use text::error_string;
