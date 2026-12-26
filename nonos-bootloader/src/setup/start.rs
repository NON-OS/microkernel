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

//! The choices setup opens with, before any screen: those kept, or the
//! defaults with the network off. A developer's emulation loader turns the
//! network on until a person has been through setup, since its lanes reach
//! the emulator's network and nobody is at them to choose. Pure, so the host
//! proofs hold it.

use super::saved::Loaded;
use crate::handoff::types::setup::{Choices, DEFAULTS, NETWORK, NETWORK_ON, POLICY};

/// The choices this boot opens with, `emulation` saying the loader is a
/// developer's emulation build.
pub fn opening(loaded: &Loaded, emulation: bool) -> Choices {
    let mut choices = loaded.choices().unwrap_or(DEFAULTS);
    choices.set(POLICY, loaded.hardened() as u8);
    if emulation && !loaded.decided() {
        choices.set(NETWORK, NETWORK_ON);
    }
    choices
}
