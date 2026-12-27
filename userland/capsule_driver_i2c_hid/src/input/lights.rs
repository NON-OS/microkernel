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

//! A keyboard's Caps Lock light brought in line with its lock after each
//! report of its keys: the output report written once per change, so a
//! keyboard that refuses it is not asked again until the lock changes. A
//! keyboard comes out of its reset with the light dark, so the set-up after
//! a reset sends it again (drive/reset.rs).

use crate::hid::write_output;
use crate::state::State;

pub fn sync_light(state: &mut State) {
    let Some(keys) = state.keys.as_ref() else { return };
    let caps = keys.caps();
    if caps == state.lit {
        return;
    }
    state.lit = caps;
    if let Some((report, n)) = keys.light_report() {
        let _ = write_output(state.i2c_port, state.addr, &state.descriptor, &report[..n]);
    }
}
