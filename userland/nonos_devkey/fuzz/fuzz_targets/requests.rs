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

//! The requests the keyring reads, after their sequence number and op: any
//! bytes are read whole or refused, never a panic, and a request that reads
//! is built back from what was read to exactly the bytes it came from. So a
//! request with bytes past its fields, or cut short, never reads.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nonos_devkey::{done_request, key_request, parse_done, parse_key, parse_publish};
use nonos_devkey::{parse_quote, parse_quoted, publish_request, quote_request, quoted_request};

/// The bytes of a built request past its sequence number, op and pad.
fn payload(request: Vec<u8>) -> Vec<u8> {
    request[8..].to_vec()
}

fuzz_target!(|data: &[u8]| {
    if let Some((pid, app)) = parse_key(data) {
        assert_eq!(key_request(1, pid, app).map(payload).as_deref(), Some(data));
    }
    if let Some((pid, proposal)) = parse_publish(data) {
        assert_eq!(publish_request(1, pid, proposal).map(payload).as_deref(), Some(data));
    }
    if let Some((pid, ticket)) = parse_done(data) {
        assert_eq!(payload(done_request(1, pid, ticket)), data);
    }
    if let Some((pid, q)) = parse_quote(data) {
        assert_eq!(quote_request(1, pid, &q).map(payload).as_deref(), Some(data));
    }
    if let Some(pid) = parse_quoted(data) {
        assert_eq!(payload(quoted_request(1, pid)), data);
    }
});
