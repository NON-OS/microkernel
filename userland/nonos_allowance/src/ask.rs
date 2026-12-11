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

//! What a spend asks the keyring to sign, read from the fields of the
//! transaction it would sign: the transfer recipient and amount, its
//! chain, and the most it could pay in fees.

/// What a spend asks the keyring to sign, as it reads the transaction.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ask {
    pub recipient: [u8; 20],
    pub amount: u128,
    pub chain: u64,
    /// Gas times max fee per gas, or none when that does not fit a u128.
    pub fee: Option<u128>,
}

impl Ask {
    /// The ask of a NOX transfer of `amount` to `recipient`, in a
    /// transaction for chain `chain_be` with gas limit `gas`, max fee per gas
    /// `max_fee` and priority fee per gas `tip`, each as the transaction
    /// carries it: big-endian. A tip above the max fee is no fee the keyring
    /// signs: its fee is none, as one past any number is.
    pub fn of_tx(
        (recipient, amount): ([u8; 20], u128),
        chain_be: [u8; 8],
        (gas, max_fee, tip): (&[u8; 32], &[u8; 32], &[u8; 32]),
    ) -> Ask {
        let fair = |f: u128| word(tip).filter(|t| *t <= f).map(|_| f);
        let fee = (word(gas).zip(word(max_fee).and_then(fair))).and_then(|(g, f)| g.checked_mul(f));
        Ask { recipient, amount, chain: u64::from_be_bytes(chain_be), fee }
    }
}

/// A big-endian 256-bit word as a u128, or none when it does not fit.
fn word(w: &[u8; 32]) -> Option<u128> {
    let (high, low) = w.split_at(16);
    let low: [u8; 16] = low.try_into().ok()?;
    high.iter().all(|b| *b == 0).then(|| u128::from_be_bytes(low))
}
