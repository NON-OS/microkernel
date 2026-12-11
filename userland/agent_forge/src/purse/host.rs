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
//! payment exactly as the capsule does; it pays no chain. It signs a
//! Statement as op 30 does, with the operator key it was given, if any.

use nonos_allowance::{Allowance, Log, Refusal, Table};

use super::keyring::Keyring;
use super::statement::{address, digest, Machine, Signed, Statement};

#[derive(Default)]
pub struct HostKeyring {
    pub table: Table,
    pub log: Log,
    /// The machine operator key; none, and it signs nothing.
    pub operator: Option<[u8; 32]>,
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

    fn sign_statement(&mut self, machine: &Machine, s: &Statement) -> Result<Signed, String> {
        let key = self.operator.as_ref().ok_or("the keyring holds no operator key")?;
        let public = nonos_secp256k1::public_key_from_secret(key).ok_or("the key is not one")?;
        let (domain_separator, struct_hash) = (machine.separator()?, s.struct_hash());
        let digest = digest(&domain_separator, &struct_hash);
        let sig = nonos_secp256k1::sign(key, &digest).ok_or("the key did not sign")?;
        let mut signature = [0u8; 65];
        signature[..32].copy_from_slice(&sig.r);
        signature[32..64].copy_from_slice(&sig.s);
        signature[64] = sig.recovery_id + 27;
        Ok(Signed { signer: address(&public), domain_separator, struct_hash, digest, signature })
    }
}
