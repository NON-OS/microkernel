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
//! The answer to a fetch request: shallow section, acknowledgement, pack.

#![no_main]
use libfuzzer_sys::fuzz_target;
use nonos_git::read_fetch_reply;

fuzz_target!(|data: &[u8]| {
    let Some((&first, rest)) = data.split_first() else { return };
    if let Ok(reply) = read_fetch_reply(rest, first & 1 == 1) {
        assert!(reply.pack.starts_with(b"PACK"));
        assert!(rest.ends_with(reply.pack), "the pack is the tail of the reply");
    }
});
