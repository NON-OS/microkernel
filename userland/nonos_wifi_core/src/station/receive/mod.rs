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

//! Received frames: checked, unprotected, and delivered, with EAPOL
//! frames sent to the supplicant.

mod check;
mod checked;
mod deliver;
mod ethertype_eapol;
mod rx;
use super::chip_rx::chip_body;
use super::cipher::open;
use super::{LinkStation, Loss};
use crate::dot11::ccmp::{pn_and_key, view};
use crate::dot11::header::{
    fc_subtype, fc_type, FC_FROM_DS, FC_PROTECTED, FC_TO_DS, TYPE_DATA, TYPE_MGMT,
};
use crate::frame::LLC_SNAP;
use alloc::vec::Vec;
use checked::*;
pub use ethertype_eapol::*;
pub use rx::*;
