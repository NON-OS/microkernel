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

pub const KEYRING_SERVICE: &[u8] = b"keyring";
pub const OP_DELETE: u16 = 3;
pub const OP_WALLET_IMPORT: u16 = 8;
pub const OP_WALLET_ADDRESS: u16 = 10;
pub const OP_LIST_WALLET_RAILS: u16 = 14;
pub const OP_WALLET_EXPORT: u16 = 15;
pub const OP_SIGN_NOX_STAKE_APPROVE: u16 = 16;
pub const OP_SIGN_NOX_STAKE: u16 = 17;
pub const OP_SIGN_NOX_UNSTAKE: u16 = 19;
pub const OP_SIGN_NOX_STAKE_LOCKED: u16 = 20;
pub const OP_WALLET_GENERATE_HD: u16 = 21;
pub const OP_WALLET_RECOVER: u16 = 22;
pub const OP_VAULT_SEAL: u16 = 23;
pub const OP_VAULT_OPEN: u16 = 24;
pub const OP_SIGN_TX: u16 = 25;
pub const OP_SHIELD_MATERIAL: u16 = 26;
pub const OP_SHIELD_SEAL: u16 = 27;
pub const OP_SHIELD_OPEN: u16 = 28;
pub const OP_WALLET_DERIVE: u16 = 29;
pub const OP_HISTORY_KEY: u16 = 75;
pub const OP_WALLET_ADDRESSES: u16 = 76;
pub const HDR_LEN: usize = 8;

// Must match `capsule_keyring/src/protocol/types.rs`.
const _: () = {
    let ops = [
        OP_WALLET_IMPORT,
        OP_WALLET_ADDRESS,
        OP_LIST_WALLET_RAILS,
        OP_WALLET_EXPORT,
        OP_SIGN_NOX_STAKE_APPROVE,
        OP_SIGN_NOX_STAKE,
        OP_SIGN_NOX_UNSTAKE,
        OP_SIGN_NOX_STAKE_LOCKED,
        OP_WALLET_GENERATE_HD,
        OP_WALLET_RECOVER,
        OP_VAULT_SEAL,
        OP_VAULT_OPEN,
        OP_SIGN_TX,
        OP_SHIELD_MATERIAL,
        OP_SHIELD_SEAL,
        OP_SHIELD_OPEN,
        OP_WALLET_DERIVE,
        OP_HISTORY_KEY,
        OP_WALLET_ADDRESSES,
    ];
    let mut i = 0;
    while i < ops.len() {
        let mut j = i + 1;
        while j < ops.len() {
            assert!(ops[i] != ops[j], "two keyring operations share an opcode");
            j += 1;
        }
        i += 1;
    }
};
