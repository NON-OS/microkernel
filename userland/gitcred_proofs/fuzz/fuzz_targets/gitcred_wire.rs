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

//! Every request frame, sealed entry and index the keyring could be handed:
//! no decoder panics; an entry that decodes re-encodes to the same bytes; an
//! index that decodes re-encodes the same and never names a generation past
//! its counter; and a table driven by decoded requests keeps its invariants
//! (no release without the person's grant, never more than SLOTS entries).
//! The same bytes as a RELEASE reply: one that is taken builds a header with
//! no CR or LF but its own ending, and placing it never panics.

#![no_main]
use libfuzzer_sys::fuzz_target;
use nonos_gitcred::client::{authorized, basic, released};
use nonos_gitcred::index::Index;
use nonos_gitcred::wire::{self, Frame};
use nonos_gitcred::{plain, Asker, Entry, Table, SLOTS};

fuzz_target!(|data: &[u8]| {
    if let Some((slot, e)) = plain::decode(data) {
        assert_eq!(plain::encode(slot, &e), data);
    }
    if let Some(i) = Index::decode(data) {
        assert_eq!(i.encode(), data);
        assert!(i.slots.iter().all(|&g| g < i.next));
    }
    if let Some(seq) = data.get(..4).map(|b| u32::from_le_bytes(b.try_into().unwrap())) {
        if let Ok(r) = released(data, seq) {
            let header = basic(&r);
            let line = header.bytes();
            assert!(line.ends_with(b"\r\n"));
            assert!(!line[..line.len() - 2].iter().any(|&b| b == b'\r' || b == b'\n'));
            let _ = authorized(data, &header);
        }
    }
    // The same bytes as each op's body, past a pid.
    let _ = wire::parse_index(Frame(data));
    let _ = wire::parse_load(Frame(data));
    let _ = wire::parse_remove(Frame(data));
    let _ = wire::parse_release(Frame(data));
    let _ = wire::parse_list(Frame(data));
    // Requests in sequence against one table: the first byte of each chunk
    // picks the op, the rest is its body.
    let mut t = Table::default();
    t.take_index(None).unwrap();
    let today = 20_000;
    for chunk in data.split(|&b| b == 0xff) {
        let Some((&op, body)) = chunk.split_first() else { continue };
        match op % 4 {
            0 => {
                if let Some(e) = wire::parse_enrol(Frame(body)) {
                    let entry = Entry {
                        generation: 0,
                        enrolled_day: 0,
                        expiry_day: e.expiry,
                        host: e.host.to_vec(),
                        prefix: e.prefix.to_vec(),
                        user: e.user.to_vec(),
                        token: e.token.to_vec(),
                    };
                    let _ = t.enrol(entry, today);
                }
            }
            1 => {
                if let Some((slot, g)) = wire::parse_remove(Frame(body)) {
                    let _ = t.remove(slot, g);
                }
            }
            2 => {
                if let Some((scheme, host, path)) = wire::parse_release(Frame(body)) {
                    // Without the person's grant, or for a caller that may
                    // not ask, nothing may come out, whatever the table holds.
                    let ungranted = Asker { may: true, granted: false };
                    assert!(t.release(ungranted, scheme, host, path, today).is_err());
                    let not_allowed = Asker { may: false, granted: true };
                    assert!(t.release(not_allowed, scheme, host, path, today).is_err());
                    // Nor over anything but https, even granted.
                    let granted = Asker { may: true, granted: true };
                    if scheme != b"https" {
                        assert!(t.release(granted, scheme, host, path, today).is_err());
                    }
                }
            }
            _ => {
                if let Some(blob) = wire::parse_load(Frame(body)) {
                    if let Some((slot, e)) = plain::decode(blob) {
                        let _ = t.load(slot, e);
                    }
                }
            }
        }
        assert!(t.len() <= SLOTS);
    }
});
