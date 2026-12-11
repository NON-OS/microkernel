// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The views READ asks of a second RPC host as well, answering EIO when the
//! two differ: those one lying host could turn into a loss. An order the
//! host shows as settled would let the dispute window pass, a credit shown
//! as nothing would keep it unclaimed, and a release shown as reproduced, or
//! a refuted claim shown as open, would install what a jury withdrew.
//! Hosts a few blocks apart can differ for a moment; the reader asks again.

/// orderOf and credit of the Escrow; reproduced and claimOf of the
/// release registry.
pub const TWO_HOSTS: [u16; 4] = [20, 22, 90, 91];

pub fn two_hosts(view: u16) -> bool {
    TWO_HOSTS.contains(&view)
}

/// Whether the second host said the first answer word for word: EIO when
/// it said another, EPROTO when it gave no single answer.
pub fn agreed(first: &[u8], second: &[alloc::vec::Vec<u8>]) -> Result<(), i32> {
    let [again] = second else { return Err(crate::EPROTO) };
    if again.as_slice() == first {
        Ok(())
    } else {
        Err(crate::EIO)
    }
}
