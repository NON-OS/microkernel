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

//! `with_dns` runs a closure while any DNS socket exists; `with_dns_at` only
//! while the generation and DNS sockets are those a lookup started with, and
//! `with_dns_link_at` likewise with the interface, to send more queries.

use smoltcp::iface::{Interface, SocketSet};

use crate::state::globals::NET;
use crate::state::types::DnsSockets;

pub fn with_dns<R>(
    f: impl FnOnce(&mut Interface, &mut SocketSet<'static>, DnsSockets) -> R,
) -> Option<R> {
    let mut guard = NET.lock();
    let state = guard.as_mut()?;
    let link = state.link.as_mut()?;
    if link.dns.iter().all(Option::is_none) {
        return None;
    }
    Some(f(&mut link.iface, &mut state.sockets, link.dns))
}

/// Run `f` on the DNS sockets `dns` names, only while they are still the ones
/// in use: in the socket set of `generation` and not replaced by a later
/// lease. A lookup kept across passes asks here, since its query handles mean
/// nothing to another socket (and smoltcp panics on a free slot).
pub fn with_dns_at<R>(
    generation: u32,
    dns: DnsSockets,
    f: impl FnOnce(&mut SocketSet<'static>) -> R,
) -> Option<R> {
    let mut guard = NET.lock();
    if super::store::generation() != generation {
        return None;
    }
    let state = guard.as_mut()?;
    if state.link.as_ref()?.dns != dns {
        return None;
    }
    Some(f(&mut state.sockets))
}

/// `with_dns_at`, with the interface too, for a lookup that asks again.
pub fn with_dns_link_at<R>(
    generation: u32,
    dns: DnsSockets,
    f: impl FnOnce(&mut Interface, &mut SocketSet<'static>) -> R,
) -> Option<R> {
    let mut guard = NET.lock();
    if super::store::generation() != generation {
        return None;
    }
    let state = guard.as_mut()?;
    let link = state.link.as_mut()?;
    if link.dns != dns {
        return None;
    }
    Some(f(&mut link.iface, &mut state.sockets))
}
