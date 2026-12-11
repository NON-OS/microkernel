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
//! What the Agora did, said on the serial line, so two booted development
//! images can be checked from outside (tools/nonos-city-gate --agora): the
//! the address of city once net.nym gives it, why it is not on the mixnet
//! when it is not, the peers it knows each time they change, and each visit
//! and message as the log of the city records it.
//! Every call is empty without `city-agora`.

#[cfg(feature = "city-agora")]
mod on {
    use alloc::format;
    use alloc::string::String;
    use core::sync::atomic::{AtomicU64, AtomicUsize, Ordering};

    use city_agora::{Address, Note, Peer};
    use nonos_libc::debug::mk_debug;

    /// The last reason said for being off the mixnet, by its address, so a
    /// reason is said once and not at every look.
    static LAST_WHY: AtomicUsize = AtomicUsize::new(0);
    /// The peers last said, as an FNV-1a hash of the line that said them.
    static LAST_PEERS: AtomicU64 = AtomicU64::new(0);

    fn say(what: &str) {
        let line = format!("[CITY-AGORA] {what}\n");
        mk_debug(line.as_ptr(), line.len());
    }

    fn hex(bytes: &[u8]) -> String {
        bytes.iter().map(|b| format!("{b:02x}")).collect()
    }

    /// net.nym gave the city its address.
    pub fn address(me: &Address) {
        LAST_WHY.store(0, Ordering::Relaxed);
        say(&format!("address {}", me.to_hex()));
    }

    /// The city is not on the mixnet, and why.
    pub fn off(why: &'static str) {
        if LAST_WHY.swap(why.as_ptr() as usize, Ordering::Relaxed) != why.as_ptr() as usize {
            say(&format!("not on the mixnet: {why}"));
        }
    }

    /// The peers known, each as the first bytes of its address and the log it
    /// named in its greeting, said when they change.
    pub fn peers(peers: &[Peer]) {
        let list: alloc::vec::Vec<String> = peers
            .iter()
            .map(|p| format!("{}:{}", hex(&p.address.peer()[..8]), hex(&p.log_id)))
            .collect();
        let line = format!("peers {}", list.join(" "));
        let hash = line
            .bytes()
            .fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3));
        if LAST_PEERS.swap(hash, Ordering::Relaxed) != hash {
            say(&line);
        }
    }

    /// A visit or message, as the log records it.
    pub fn noted(note: &Note) {
        let way = |inbound: bool| if inbound { "from" } else { "to" };
        match note {
            Note::Visit { inbound, peer, city, through_seq } => say(&format!(
                "visit {} peer {} city {} through record {through_seq}",
                if *inbound { "served" } else { "made" },
                hex(&peer[..8]),
                hex(city),
            )),
            Note::Message { inbound, peer, text, .. } => {
                say(&format!("message {} peer {}: {text}", way(*inbound), hex(&peer[..8])))
            }
        }
    }
}

#[cfg(not(feature = "city-agora"))]
mod on {
    use city_agora::{Address, Note, Peer};

    pub fn address(_me: &Address) {}

    pub fn peers(_peers: &[Peer]) {}

    pub fn off(_why: &'static str) {}

    pub fn noted(_note: &Note) {}
}

pub use on::{address, noted, off, peers};
