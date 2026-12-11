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

//! The `OP_GET_LINUX_POLICY` reply as init reads it (I-C5): a local copy of
//! the wire of nonos_market_proto::linux_policy, as the plan asks of a track that
//! does not link the crate of another. market_proofs includes this file and
//! holds it to the writer of market_proto (abi_v3/linux_policy_kernel.rs).
//!
//! Body: version 2 | kind (0 none, 1 policy, 2 refused) | package_hash[32]
//! of the release answered for | for kind 1 only, policy[256] |
//! listing_key[32] | release_key[32] | listed arguments, up to
//! MARKET_ARGS_MAX bytes. Anything else is None.

extern crate alloc;

use alloc::boxed::Box;
use alloc::vec::Vec;

pub(crate) const VERSION: u8 = 2;
pub(crate) const MARKET_ARG_LEN: usize = 320;
pub(crate) const MARKET_ARGS_MAX: usize = 1024;

#[derive(Clone, PartialEq, Eq, Debug)]
pub(crate) enum LinuxPolicyReply {
    /// No policy rides with the release: the install role is sent "-".
    NoPolicy,
    /// The bytes of argv m: policy | listing_key | release_key, then the
    /// the listed arguments of the release, empty for none.
    Policy(Box<[u8; MARKET_ARG_LEN]>, Vec<u8>),
    /// The market does not vouch for the policy: the install is refused.
    Refused,
}

/// The answer, and the package hash of the release it was made from.
pub(crate) fn parse(body: &[u8]) -> Option<(LinuxPolicyReply, [u8; 32])> {
    if body.len() < 2 + 32 || body[0] != VERSION {
        return None;
    }
    let kind = body[1];
    let mut hash = [0u8; 32];
    hash.copy_from_slice(&body[2..34]);
    let rest = &body[34..];
    let reply = if kind == 0 && rest.is_empty() {
        LinuxPolicyReply::NoPolicy
    } else if kind == 2 && rest.is_empty() {
        LinuxPolicyReply::Refused
    } else if kind == 1
        && rest.len() >= MARKET_ARG_LEN
        && rest.len() <= MARKET_ARG_LEN + MARKET_ARGS_MAX
    {
        let mut m = [0u8; MARKET_ARG_LEN];
        m.copy_from_slice(&rest[..MARKET_ARG_LEN]);
        LinuxPolicyReply::Policy(Box::new(m), rest[MARKET_ARG_LEN..].to_vec())
    } else {
        return None;
    };
    Some((reply, hash))
}

/// The answer, if it was made from the release init holds the pin of; None
/// when the market answered for another, as when the index was replaced
/// between init asks.
pub(crate) fn held_to(
    answer: (LinuxPolicyReply, [u8; 32]),
    pin: &[u8; 32],
) -> Option<LinuxPolicyReply> {
    let (reply, hash) = answer;
    (hash == *pin).then_some(reply)
}
