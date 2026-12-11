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

//! The keyring on the host: the allowance table of the keyring capsule and
//! refusal log (nonos_allowance), held in process. It checks and counts a
//! payment exactly as the capsule does; it signs nothing, since on the host
//! no chain is paid.

use nonos_allowance::{Allowance, Log, Refusal, Table};

use super::keyring::Keyring;

#[derive(Default)]
pub struct HostKeyring {
    pub table: Table,
    pub log: Log,
}

impl Keyring for HostKeyring {
    fn allow(&mut self, a: Allowance) -> Result<(), Refusal> {
        self.table.allow(a)
    }

    fn spend(
        &mut self,
        agent: &[u8; 32],
        recipient: &[u8; 20],
        amount: u128,
    ) -> Result<(), Refusal> {
        match self.table.check(agent, recipient, amount) {
            Ok(_) => {
                self.table.charge(agent, amount);
                Ok(())
            }
            Err(why) => {
                self.log.record(*agent, *recipient, amount, why);
                Err(why)
            }
        }
    }
}
