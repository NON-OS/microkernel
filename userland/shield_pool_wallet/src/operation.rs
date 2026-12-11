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

//! A proved withdrawal as the ERC-4337 operation of the pool, in the
//! `handleOps` call any account can send to the EntryPoint.

use shielded_pool_core::account::{handle_ops_call, withdrawal, ENTRY_POINT};

use crate::{Call, Gas, Proved, Session, Stop};

impl Session {
    /// The `handleOps` call that carries `proved`, a withdrawal built by
    /// `withdraw_by_operation` with the same `gas`. The EntryPoint pays
    /// `beneficiary`, the account that sends the call, for the gas out of
    /// the relay of the note; what the relay does not use goes to the
    /// account the withdrawal names.
    pub fn operation(
        &self,
        proved: &Proved,
        gas: Gas,
        beneficiary: [u8; 20],
    ) -> Result<Call, Stop> {
        let op = withdrawal(&self.pool().address, proved, gas).map_err(|_| Stop::Build)?;
        Ok(Call { to: ENTRY_POINT, value: 0, data: handle_ops_call(&op, &beneficiary) })
    }
}
