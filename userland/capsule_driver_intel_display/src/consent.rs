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
//! The consent strip asked of the kernel at each turn of the serve loop,
//! into the rows the engine keeps for output 0 (display/consent.rs). Only
//! the holder of the scanout claim is answered, and every refusal reads as
//! nothing new, so a driver the kernel does not hand the strip shows none.

use nonos_gfx_serve::band::answer;
use nonos_gfx_serve::Shadow;
use nonos_libc::{mk_consent_band, CONSENT_BAND_AGAIN};

use crate::setup::Engine;

pub fn turn(d: &mut Engine, shadow: &Shadow) {
    let Some((width, height, again, px)) = d.consent_rows() else { return };
    let Some(len) = px.len().checked_mul(4) else { return };
    let flags = if again { CONSENT_BAND_AGAIN } else { 0 };
    let r = mk_consent_band(width.into(), height.into(), flags, px.as_mut_ptr().cast(), len as u64);
    d.consent_heed(answer(r, height), shadow);
}
