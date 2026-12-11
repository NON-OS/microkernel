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

//! Logs and calls as the pool writes them: the calls encoded by the core
//! abi module itself, the logs by the event signatures with their indexed
//! index and data words.

use shield_pool_chain::{Log, PAY_TOPIC, TRANSFER_TOPIC};
use shielded_pool_core::account::abi::{pay_call, settle_call};
use shielded_pool_core::payment::Pay;
use stark8::keccak::keccak256;

pub const ASSET: [u8; 20] = [0x11; 20];
pub const CM: [u8; 32] = [0x22; 32];

fn uint(v: u64) -> [u8; 32] {
    let mut w = [0u8; 32];
    w[24..].copy_from_slice(&v.to_be_bytes());
    w
}

pub fn log(signature: &str, index: u64, words: &[[u8; 32]]) -> Log {
    Log { topics: vec![keccak256(signature.as_bytes()), uint(index)], data: words.concat() }
}

pub fn payment() -> Vec<u8> {
    (0..1186u32).map(|i| (i % 251) as u8).collect()
}

pub fn pay_input(payment: &[u8]) -> Vec<u8> {
    let pay = Pay { asset: ASSET, units: 5, t: [1, 2, 3, 4], cm: CM, payment: payment.to_vec() };
    pay_call(&pay)
}

pub fn pay_log(index: u64, payment: &[u8]) -> Log {
    log(PAY_TOPIC, index, &[CM, keccak256(payment)])
}

pub fn record() -> Vec<u8> {
    (0..1506u32).map(|i| (i % 241) as u8).collect()
}

pub fn settle_input(record: &[u8], idx: &[u64]) -> Vec<u8> {
    settle_call(record, &[0xab; 100], &[0x33; 20], idx)
}

pub fn transfer_log(index: u64, record: &[u8]) -> Log {
    log(TRANSFER_TOPIC, index, &[keccak256(record)])
}
