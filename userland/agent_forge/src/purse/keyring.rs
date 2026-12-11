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

//! The keyring as the forge sees it: the owner allows each agent, and each
//! payment an agent asks for is granted or refused by the keyring alone.

use nonos_allowance::{Allowance, Refusal};

pub trait Keyring {
    /// The allowance of the owner for one agent.
    fn allow(&mut self, a: Allowance) -> Result<(), Refusal>;
    /// Pays `amount` to `recipient` for `agent`, if its allowance covers it.
    fn spend(
        &mut self,
        agent: &[u8; 32],
        recipient: &[u8; 20],
        amount: u128,
    ) -> Result<(), Refusal>;
}
