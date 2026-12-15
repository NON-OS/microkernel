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

//! The ingest of the market capsule without `load_local`, the publish path
//! of a local catalogue, which these tests never reach.

#[path = "../../../userland/capsule_market/src/ingest/error.rs"]
mod error;
#[path = "ingest_load.rs"]
mod load;

pub use error::IngestError;
pub use load::load_verified;
