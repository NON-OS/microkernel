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

/*
 * Whether a publisher call landed, from the view answer of landed_read.rs (the
 * raw words, read strictly). allowance: one uint256. bondOf: payee,
 * publisherKey, amount net of slashes, unlockAt, slashed. deliveryAgentOf: one address. releaseOf:
 * releaseHash, bondId, publishedAt, withdrawn. anchoredAt: one uint64.
 * credit: one uint256. listingOf: machineId, the nine words of the listing,
 * active, stakeLocked, open. machineOf: operator, slot, attestations,
 * status, exitAt, owner, akX, akY, release, bond, locked, rewardDebt. Any
 * other count or shape is not landed. machineIdOf, the first read of a
 * registration: one word, the id its key registers under now, never zero
 * (registers_under); machineOf is then read for that id.
 */

use super::abi::{uint, word_u64};
use super::call::Publisher;
use super::decode_words::{address, amount};

pub fn landed(p: &Publisher, words: &[[u8; 32]]) -> bool {
    use Publisher::*;
    let set = |t: &[u8; 32]| word_u64(t).is_some_and(|t| t != 0);
    match (p, words) {
        (Approve { amount: a, .. }, [w]) => *w == uint(*a),
        (Bond { publisher_key, amount: a }, [payee, key, held, _, _]) => {
            let ours = address(payee).is_some_and(|x| x != [0; 20]) && key == publisher_key;
            ours && amount(held).is_some_and(|h| h >= *a)
        }
        (SetDeliveryAgent { agent, .. }, [w]) => address(w) == Some(*agent),
        (RequestUnbond { .. }, [_, _, _, unlock, _]) => set(unlock),
        (WithdrawBond { .. }, [_, _, held, _, _]) => *held == [0; 32],
        (Publish { release_hash, bond_id, .. }, [hash, bond, at, gone]) => {
            hash == release_hash && bond == bond_id && set(at) && *gone == [0; 32]
        }
        (WithdrawRelease { .. }, [_, _, _, gone]) => *gone == uint(1),
        (Anchor { .. }, [at]) => set(at),
        (
            WithdrawSaleCredit { .. } | WithdrawEscrowCredit { .. } | WithdrawBondCredit { .. },
            [credit],
        ) => *credit == [0; 32],
        (List { listing, statement, .. }, [machine, rest @ ..]) if rest.len() == 12 => {
            *machine == statement.machine_id && rest[..9] == listing.words() && rest[9] == uint(1)
        }
        (
            Register { registration: r, amount: a, .. },
            [op, _, _, status, _, owner, x, y, _, held, ..],
        ) => {
            let who = address(op) == Some(r.operator) && address(owner) == Some(r.owner);
            let key = *x == r.ak_x && *y == r.ak_y;
            who && key && *status == uint(1) && amount(held).is_some_and(|h| h >= *a)
        }
        _ => false,
    }
}

/// The id in the answer of machineIdOf, the first read of a registration.
pub fn registers_under(p: &Publisher, words: &[[u8; 32]]) -> Option<[u8; 32]> {
    match p {
        Publisher::Register { .. } => nonos_nox_work::machine_id_read(words),
        _ => None,
    }
}
