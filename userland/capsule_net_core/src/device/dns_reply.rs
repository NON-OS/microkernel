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

//! Take a DNS reply only for a query in flight. Each query net.core sends is
//! noted as it leaves: the server, our source port, the transaction id and
//! the question. A UDP frame that comes in from port 53, or to a port a
//! noted query left from, is a reply: it is taken only when it answers a
//! noted query exactly, from that server and port 53, to that port, with
//! that id and that one question, within the lookup's time, and the query
//! is closed by the first reply taken. Anything else of that kind is
//! dropped, malformed or not. Kept free of smoltcp and of net.core's state
//! so the host proofs drive it unchanged.

/// How long a query may be answered after it left: a lookup's own limit.
pub const WINDOW_MS: i64 = 3000;
/// How many queries in flight are noted; the oldest makes way.
pub const NOTED_MAX: usize = 32;
/// The longest question name on the wire.
const NAME_MAX: usize = 255;

const DNS_PORT: u16 = 53;

/// One query in flight.
#[derive(Clone, Copy)]
struct Query {
    server: [u8; 4],
    port: u16,
    id: u16,
    name: [u8; NAME_MAX],
    name_len: usize,
    qtype: u16,
    sent_ms: i64,
}

/// A UDP datagram in an Ethernet IPv4 frame.
struct Udp<'a> {
    src: [u8; 4],
    dst: [u8; 4],
    src_port: u16,
    dst_port: u16,
    payload: &'a [u8],
}

/// The question of a DNS message: id, whether it is a response, its one
/// question's wire name and type.
struct Question<'a> {
    id: u16,
    response: bool,
    name: &'a [u8],
    qtype: u16,
}

/// What a received frame is.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Verdict {
    /// Not a DNS reply: left to the stack as before.
    Pass,
    /// A reply to a query in flight: taken, and the query closed.
    Take,
    /// A DNS reply that answers no query in flight: dropped.
    Drop,
}

/// The queries in flight.
pub struct Noted {
    queries: [Option<Query>; NOTED_MAX],
}

impl Default for Noted {
    fn default() -> Self {
        Self::new()
    }
}

impl Noted {
    pub const fn new() -> Self {
        Self { queries: [None; NOTED_MAX] }
    }

    /// Note `frame` if it is a DNS query leaving for port 53.
    pub fn sent(&mut self, frame: &[u8], now_ms: i64) {
        let Some(udp) = udp(frame) else { return };
        if udp.dst_port != DNS_PORT {
            return;
        }
        let Some(q) = question(udp.payload) else { return };
        if q.response || q.name.len() > NAME_MAX {
            return;
        }
        let mut name = [0u8; NAME_MAX];
        name[..q.name.len()].copy_from_slice(q.name);
        let query = Query {
            server: udp.dst,
            port: udp.src_port,
            id: q.id,
            name,
            name_len: q.name.len(),
            qtype: q.qtype,
            sent_ms: now_ms,
        };
        let slot = match self.queries.iter().position(Option::is_none) {
            Some(free) => free,
            None => self.oldest(),
        };
        self.queries[slot] = Some(query);
    }

    /// What to do with the received `frame`.
    pub fn received(&mut self, frame: &[u8], now_ms: i64) -> Verdict {
        let Some((src_port, dst_port)) = ports(frame) else { return Verdict::Pass };
        let from_dns = src_port == DNS_PORT;
        let to_query = self.queries.iter().flatten().any(|q| q.port == dst_port);
        if !from_dns && !to_query {
            return Verdict::Pass;
        }
        self.expire(now_ms);
        let Some(udp) = udp(frame) else { return Verdict::Drop };
        let Some(q) = question(udp.payload) else { return Verdict::Drop };
        let hit = self.queries.iter().position(|slot| {
            slot.as_ref().is_some_and(|n| {
                q.response
                    && udp.src_port == DNS_PORT
                    && udp.src == n.server
                    && udp.dst_port == n.port
                    && q.id == n.id
                    && q.qtype == n.qtype
                    && q.name == &n.name[..n.name_len]
            })
        });
        let Some(i) = hit else { return Verdict::Drop };
        let (port, id) = self.queries[i].map(|n| (n.port, n.id)).unwrap_or_default();
        for slot in self.queries.iter_mut() {
            if slot.is_some_and(|n| n.port == port && n.id == id) {
                *slot = None;
            }
        }
        Verdict::Take
    }

    fn expire(&mut self, now_ms: i64) {
        for slot in self.queries.iter_mut() {
            if slot.is_some_and(|n| now_ms.saturating_sub(n.sent_ms) > WINDOW_MS) {
                *slot = None;
            }
        }
    }

    fn oldest(&self) -> usize {
        let mut at = 0;
        for (i, slot) in self.queries.iter().enumerate() {
            let sent = slot.map_or(i64::MIN, |n| n.sent_ms);
            if sent < self.queries[at].map_or(i64::MIN, |n| n.sent_ms) {
                at = i;
            }
        }
        at
    }
}

fn be16(b: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_be_bytes([*b.get(at)?, *b.get(at + 1)?]))
}

/// Whether `frame` is Ethernet IPv4 carrying UDP, whole or not.
fn ipv4_udp(frame: &[u8]) -> bool {
    be16(frame, 12) == Some(0x0800) && frame.get(14 + 9) == Some(&17)
}

/// The UDP ports of an Ethernet IPv4 frame that starts a UDP datagram, whole
/// or not; None for anything else, a later fragment included.
fn ports(frame: &[u8]) -> Option<(u16, u16)> {
    if !ipv4_udp(frame) {
        return None;
    }
    let ip = frame.get(14..)?;
    let ihl = usize::from(ip.first()? & 0x0f) * 4;
    if be16(ip, 6)? & 0x1fff != 0 || ihl < 20 {
        return None;
    }
    Some((be16(ip, ihl)?, be16(ip, ihl + 2)?))
}

/// The UDP datagram of an Ethernet IPv4 frame, when it is one, whole, and
/// not a fragment.
fn udp(frame: &[u8]) -> Option<Udp<'_>> {
    if !ipv4_udp(frame) {
        return None;
    }
    let ip = frame.get(14..)?;
    let ihl = usize::from(ip.first()? & 0x0f) * 4;
    if ip.first()? >> 4 != 4 || ihl < 20 {
        return None;
    }
    let total = usize::from(be16(ip, 2)?);
    if be16(ip, 6)? & 0x3fff != 0 {
        return None;
    }
    let u = ip.get(ihl..total)?;
    let len = usize::from(be16(u, 4)?);
    if len < 8 || len > u.len() {
        return None;
    }
    Some(Udp {
        src: ip.get(12..16)?.try_into().ok()?,
        dst: ip.get(16..20)?.try_into().ok()?,
        src_port: be16(u, 0)?,
        dst_port: be16(u, 2)?,
        payload: u.get(8..len)?,
    })
}

/// The one question of a DNS message, its name in plain labels.
fn question(m: &[u8]) -> Option<Question<'_>> {
    if be16(m, 4)? != 1 {
        return None;
    }
    let mut at = 12;
    loop {
        let len = usize::from(*m.get(at)?);
        if len & 0xc0 != 0 {
            return None;
        }
        at += 1 + len;
        if len == 0 {
            break;
        }
    }
    let name = m.get(12..at)?;
    if name.len() > NAME_MAX {
        return None;
    }
    Some(Question { id: be16(m, 0)?, response: m.get(2)? & 0x80 != 0, name, qtype: be16(m, at)? })
}
