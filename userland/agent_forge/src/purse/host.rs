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

//! A stand-in for the keyring on a host, not the keyring: the keyring
//! capsule allowance table and refusal log (nonos_allowance), held in the
//! the process of forge. It checks and counts a payment exactly as the
//! capsule does, but it holds no wallet key, signs no transaction and pays
//! nothing on any chain; a granted payment here is a count, not a payment. It signs a
//! Statement as op 30 does, with the operator key it was given, if any.

use std::time::Instant;

use nonos_allowance::{Allowance, Ask, Log, Refusal, Table};

use super::keyring::Keyring;
use super::statement::{address, digest, Machine, Signed, Statement};

#[derive(Default)]
pub struct HostKeyring {
    pub table: Table,
    pub log: Log,
    /// The machine operator key; none, and it signs nothing.
    pub operator: Option<[u8; 32]>,
    /// Its uptime, by which allowances expire.
    pub clock: Clock,
}

/// Time since the keyring started, as the uptime of the capsule is.
pub struct Clock(Instant);

impl Default for Clock {
    fn default() -> Clock {
        Clock(Instant::now())
    }
}

impl Clock {
    pub fn ms(&self) -> u64 {
        u64::try_from(self.0.elapsed().as_millis()).unwrap_or(u64::MAX)
    }
}

impl Keyring for HostKeyring {
    fn allow(&mut self, mut a: Allowance, for_ms: u64) -> Result<(), Refusal> {
        let now = self.clock.ms();
        a.expires = now.saturating_add(for_ms);
        self.table.allow(a, now)
    }

    fn revoke(&mut self, agent: &[u8; 32]) -> Result<(), Refusal> {
        self.table.revoke(agent, 0)
    }

    fn spend(&mut self, agent: &[u8; 32], ask: &Ask) -> Result<(), Refusal> {
        match self.table.check(agent, ask, self.clock.ms()) {
            Ok(_) => {
                self.table.charge(agent, ask.amount);
                Ok(())
            }
            Err(why) => {
                self.log.record(*agent, ask.recipient, ask.amount, why);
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
