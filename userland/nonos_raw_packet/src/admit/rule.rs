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
//! The admission rule itself.

use super::{lab_host, Admitted, Lab, Refusal};
use crate::ipv4::{self, PROTO_ICMP, PROTO_TCP, PROTO_UDP};
use crate::{icmp, tcp, udp};

pub fn admit(packet: &[u8], lab: &Lab) -> Result<Admitted, Refusal> {
    let h = ipv4::parse(packet).map_err(Refusal::Malformed)?;
    if h.total_len != packet.len() || h.fragment || h.ttl == 0 {
        return Err(Refusal::Shape);
    }
    if h.src != lab.addr {
        return Err(Refusal::Source);
    }
    if !lab_host(h.dst, lab) {
        return Err(Refusal::Destination);
    }
    let body = h.payload(packet);
    match h.proto {
        PROTO_TCP => {
            tcp::parse(body, h.src, h.dst).map_err(Refusal::Malformed)?;
        }
        PROTO_UDP => {
            let u = udp::parse(body, h.src, h.dst).map_err(Refusal::Malformed)?;
            if u.len != body.len() {
                return Err(Refusal::Shape);
            }
        }
        PROTO_ICMP => {
            let m = icmp::parse(body).map_err(Refusal::Malformed)?;
            if icmp::is_error(m.kind) {
                return Err(Refusal::Protocol);
            }
        }
        _ => return Err(Refusal::Protocol),
    }
    Ok(Admitted { proto: h.proto, dst: h.dst })
}
