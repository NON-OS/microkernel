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
//! Whether a request gets the fitted model it names. A fitted mixture
//! gives the bits of the full model (tide_engine_proofs' `fitted`), so it
//! passes every sealed test the full model passes; it is served only to a
//! request that allows it, only for a mixture streamed from the drive,
//! only from a file whose bytes give the digest the request named, and
//! only when its experts fit the memory left. Anything else is served the
//! full model, and its receipts name no fitted model.

use tide_engine::tide::{Fitted, FittedError};

/// What the request and the open model say.
pub struct Asked<'a> {
    pub model: &'a [u8; 32],
    pub fitted: &'a [u8; 32],
    pub allowed: bool,
    pub layers: usize,
    pub experts: usize,
}

/// Why the full model is served.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Why {
    /// The request names no fitted model.
    NotNamed,
    /// It names one but does not allow one.
    NotAllowed,
    /// The model is not a mixture: nothing to fit.
    NoExperts,
    /// No file of the fitted model on the volume, or one past `most_bytes`.
    NoFile,
    /// A file that is not the fitted model named.
    Refused(FittedError),
    /// Its experts do not fit the memory left.
    Room,
}

/// The longest a fitted file of the shape of the model can be: every layer
/// keeping every expert.
pub fn most_bytes(layers: usize, experts: usize) -> u64 {
    (layers as u64).saturating_mul((experts as u64).saturating_add(1)).saturating_mul(4)
}

/// Whether the file is to be looked for at all.
pub fn wanted(a: &Asked) -> Result<(), Why> {
    if *a.fitted == [0; 32] {
        return Err(Why::NotNamed);
    }
    if !a.allowed {
        return Err(Why::NotAllowed);
    }
    if a.experts == 0 {
        return Err(Why::NoExperts);
    }
    Ok(())
}

/// The fitted model, from `file` (the bytes of the volume, if it had them) and
/// `size`, the bytes its experts would hold, against `room`.
pub fn choose(
    a: &Asked,
    file: Option<&[u8]>,
    size: impl FnOnce(&Fitted) -> u64,
    room: u64,
) -> Result<Fitted, Why> {
    wanted(a)?;
    let bytes = file.ok_or(Why::NoFile)?;
    let f = Fitted::named(bytes, a.layers, a.experts, a.model, a.fitted).map_err(Why::Refused)?;
    if size(&f) > room {
        return Err(Why::Room);
    }
    Ok(f)
}
