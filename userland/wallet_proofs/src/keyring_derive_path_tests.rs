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

//! The keyring derives a further account on the path the wallet names: no
//! path byte or 0 keeps m/44'/60'/0'/0/i, 1 takes the account's own hardened
//! branch m/44'/60'/i'/0/0, anything else is refused, read from the source.

const DERIVE: &str = include_str!("../../capsule_keyring/src/server/handlers/wallet_derive.rs");
const HD: &str = include_str!("../../capsule_keyring/src/server/hd.rs");

#[test]
fn the_path_byte_picks_the_branch_and_anything_else_is_refused() {
    for arm in [
        "Some([]) => false,",
        "Some([0]) => false,",
        "Some([1]) => true,",
        "_ => return encode_response(req.seq, EINVAL, &[]),",
    ] {
        assert!(DERIVE.contains(arm), "{arm}");
    }
    assert!(DERIVE.contains("super::super::hd::account_key_on(used, index, branched)"));
    assert!(HD.contains("true => derive_eth_key_branch(&seed, syscall_pubkey, index, &mut key),"));
    assert!(HD.contains("false => derive_eth_key_at(&seed, syscall_pubkey, index, &mut key),"));
    assert!(
        HD.contains("account_key_on(indices, index, false)"),
        "the old callers keep the old path"
    );
}
