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

//! A played server for hostile flights: it answers one client with an
//! X25519 ServerHello and seals whatever handshake bytes it is given under
//! the real handshake keys, so a fuzz input or a recorded seed reaches the
//! parsers past the record layer. It signs nothing: no flight it builds can
//! verify. The fuzz target `tls_flight` and `tests/hostile_flight.rs` share it.

use std::sync::OnceLock;
use std::vec::Vec;

use crate::client_flight::client_flight;
use crate::digest::Hash;
use crate::flight::ClientFlight;
use crate::traffic_keys::TrafficKeys;
use crate::transcript::Transcript;

/// The suite the ServerHello picks.
pub const SUITE: u16 = 0x1301;
/// The host the client asks for.
pub const HOST: &[u8] = b"example.com";
/// The time the checks run at.
pub const NOW: u64 = 20261001000000;

/// Add a correct Finished over the messages before it.
pub const FINISHED: u8 = 1;
/// Seal the messages in records of the given size instead of one record.
pub const SPLIT: u8 = 2;
/// Seal the last record as an alert instead of a handshake record.
pub const ALERT_LAST: u8 = 4;
/// Flip a bit of the sealed bytes, as far in as the size says.
pub const FLIP: u8 = 8;
/// Put the messages on the wire again, unsealed, after the records.
pub const RAW_TAIL: u8 = 0x40;
/// Cut the flight short, as far as the size says.
pub const CUT: u8 = 0x80;

/// The client, the ServerHello record answering it, and the keys and
/// transcript that ServerHello leads to; made once.
pub struct Server {
    pub client: ClientFlight,
    pub hello: Vec<u8>,
    pub keys: TrafficKeys,
    pub transcript: Transcript,
}

/// The one played server.
pub fn server() -> &'static Server {
    static S: OnceLock<Server> = OnceLock::new();
    S.get_or_init(|| {
        let client = client_flight(HOST).expect("a client flight");
        let (share, sid) = client_share(&client.handshake);
        let private = [0x42u8; 32];
        let (mut public, mut shared) = ([0u8; 32], [0u8; 32]);
        assert_eq!(nonos_libc::crypto_x25519_public(private.as_ptr(), public.as_mut_ptr()), 32);
        let agreed =
            nonos_libc::crypto_x25519_shared(private.as_ptr(), share.as_ptr(), shared.as_mut_ptr());
        assert_eq!(agreed, 32);
        let mut sh = std::vec![0x03, 0x03];
        sh.extend_from_slice(&[0x5A; 32]);
        sh.push(32);
        sh.extend_from_slice(&sid);
        sh.extend_from_slice(&SUITE.to_be_bytes());
        sh.push(0);
        let mut ext = std::vec![0x00, 0x2b, 0x00, 0x02, 0x03, 0x04, 0x00, 0x33, 0x00, 0x24];
        ext.extend_from_slice(&[0x00, 0x1d, 0x00, 0x20]);
        ext.extend_from_slice(&public);
        sh.extend_from_slice(&(ext.len() as u16).to_be_bytes());
        sh.extend_from_slice(&ext);
        let mut msg = std::vec![2, 0, (sh.len() >> 8) as u8, sh.len() as u8];
        msg.extend_from_slice(&sh);
        let mut transcript = Transcript::new(Hash::of(SUITE));
        transcript.push(&client.handshake);
        transcript.push(&msg);
        let keys =
            crate::schedule::handshake_keys(&shared, &transcript.digest(), SUITE).expect("keys");
        let mut hello = std::vec![22, 0x03, 0x03];
        hello.extend_from_slice(&(msg.len() as u16).to_be_bytes());
        hello.extend_from_slice(&msg);
        Server { client, hello, keys, transcript }
    })
}

/// The wire: the hello, then `msgs` sealed as `flags` say, in records of
/// `size` bytes when they are split.
pub fn flight(s: &Server, flags: u8, size: usize, msgs: &[u8]) -> Vec<u8> {
    let mut plain = msgs.to_vec();
    if flags & FINISHED != 0 {
        let mut t = s.transcript.clone();
        t.push(&plain);
        let mac =
            crate::finished_value::finished_value(t.hash(), s.keys.server_secret(), &t.digest());
        if let Some(mac) = mac {
            plain.extend_from_slice(&[20, 0, 0, mac.len() as u8]);
            plain.extend_from_slice(&mac);
        }
    }
    let mut out = s.hello.clone();
    let chunk = if flags & SPLIT != 0 { size.max(1) } else { plain.len().max(1) };
    let k = &s.keys;
    for (seq, part) in plain.chunks(chunk).enumerate() {
        let last = (seq + 1) * chunk >= plain.len();
        let inner = if flags & ALERT_LAST != 0 && last { 21 } else { 22 };
        let sealed =
            crate::record_seal::seal(k.suite, &k.server_key, &k.server_iv, seq as u64, inner, part);
        out.extend(sealed.unwrap_or_default());
    }
    let sealed = out.len() - s.hello.len();
    if flags & FLIP != 0 && sealed > 0 {
        let at = s.hello.len() + size % sealed;
        out[at] ^= 0x80;
    }
    if flags & RAW_TAIL != 0 {
        out.extend_from_slice(msgs);
    }
    if flags & CUT != 0 {
        out.truncate(s.hello.len() + (out.len() - s.hello.len()) * size.min(256) / 257);
    }
    out
}

/// A fuzz input or seed as a flight: a flags byte, a size byte (the
/// record size less one), then the handshake messages.
pub fn from_input(data: &[u8]) -> Option<Vec<u8>> {
    let (&flags, rest) = data.split_first()?;
    let (&size, msgs) = rest.split_first()?;
    Some(flight(server(), flags, usize::from(size) + 1, msgs))
}

/// The client's X25519 share and session id, out of its ClientHello.
fn client_share(ch: &[u8]) -> ([u8; 32], [u8; 32]) {
    let body = &ch[4..];
    let mut sid = [0u8; 32];
    sid.copy_from_slice(&body[35..67]);
    let u16_at = |at: usize| usize::from(u16::from_be_bytes([body[at], body[at + 1]]));
    let mut at = 67;
    at += 2 + u16_at(at);
    at += 1 + usize::from(body[at]);
    let end = at + 2 + u16_at(at);
    at += 2;
    while at < end {
        let (kind, len) = (u16_at(at), u16_at(at + 2));
        if kind == 0x0033 {
            let shares = &body[at + 6..at + 4 + len];
            let mut s = 0;
            while s < shares.len() {
                let klen = usize::from(u16::from_be_bytes([shares[s + 2], shares[s + 3]]));
                if shares[s..s + 2] == [0x00, 0x1d] {
                    let mut key = [0u8; 32];
                    key.copy_from_slice(&shares[s + 4..s + 4 + klen]);
                    return (key, sid);
                }
                s += 4 + klen;
            }
        }
        at += 4 + len;
    }
    panic!("the client offered an X25519 share")
}
