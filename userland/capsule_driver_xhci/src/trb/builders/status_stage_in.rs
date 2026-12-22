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

//! A Status Stage TRB for an IN status.

use crate::constants::{TRB_DIR_IN, TRB_TYPE_STATUS_STAGE};
use crate::trb::Trb;
pub fn status_stage_in(cycle: bool) -> Trb {
    let mut trb = Trb::zero();
    trb.set_ioc(true);
    trb.set_type(TRB_TYPE_STATUS_STAGE);
    trb.d3 |= TRB_DIR_IN;
    trb.set_cycle(cycle);
    trb
}
