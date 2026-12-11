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

/*
 * The bonded machine a release row is bound to on the work market.
 * NoxListingRegistry takes the bondId of publish to be a NoxMachineBond machine
 * id and refuses the call unless its sender is the operator of that machine
 * while the machine is active; readers drop the rows of a machine that is
 * not. So the row names the machine typed on the publish screen, and
 * the twelve words of machineOf (view 81, bond_state.vy Machine: operator
 * first, status fourth) must show it active and operated by this account
 * before the call is built. isActive also asks that the latest
 * attested release still counts, which machineOf does not show: that
 * refusal comes from the chain.
 */

use super::decode_words::address;
use super::why::Why;

/// bond_state.vy ACTIVE.
const ACTIVE: u8 = 1;

/// The machine typed, and the words of machineOf once read for it.
#[derive(Clone, Copy, Debug)]
pub struct Machine<'w> {
    pub id: Option<[u8; 32]>,
    pub words: Option<&'w [[u8; 32]]>,
}

/// The status word of machineOf (the fourth) says Active.
pub fn active(m: &[[u8; 32]]) -> bool {
    m.get(3).is_some_and(|w| w[..31] == [0; 31] && w[31] == ACTIVE)
}

/// The machine id, once its words show it active and operated by `me`.
pub(super) fn operated(m: &Machine, me: &[u8; 20]) -> Result<[u8; 32], Why> {
    let id = m.id.ok_or(Why::NoMachine)?;
    let words = m.words.ok_or(Why::MachineUnread)?;
    if !active(words) {
        return Err(Why::MachineInactive);
    }
    match words.first().and_then(address) {
        Some(operator) if operator == *me => Ok(id),
        _ => Err(Why::NotOperator),
    }
}
