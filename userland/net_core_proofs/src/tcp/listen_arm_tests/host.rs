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


//! A smoltcp interface with clients, and the listener of net.core stepped on it.

use smoltcp::iface::{Config, Interface, SocketHandle, SocketSet};
use smoltcp::socket::tcp::{Socket, SocketBuffer, State};
use smoltcp::time::{Duration, Instant};
use smoltcp::wire::{HardwareAddress, IpAddress, IpCidr, IpEndpoint};

use super::super::link::Link;
use super::super::listeners::arm::{arm, ready};
use super::super::listeners::table::Listeners;
use crate::tcp_liveness;

pub(super) const PORT: u16 = 2222;
pub(super) const OWNER: u32 = 31;

pub(super) fn socket() -> Socket<'static> {
    let mut s = Socket::new(SocketBuffer::new(vec![0; 4096]), SocketBuffer::new(vec![0; 4096]));
    tcp_liveness::arm(&mut s);
    s
}

pub(super) struct Host<const B: usize> {
    pub(super) link: Link,
    pub(super) iface: Interface,
    pub(super) sockets: SocketSet<'static>,
    pub(super) table: Listeners<SocketHandle, 1, B>,
    pub(super) handle: u32,
    pub(super) now: Instant,
}

impl<const B: usize> Host<B> {
    pub(super) fn listening() -> Self {
        let mut link = Link::default();
        let mut iface = Interface::new(Config::new(HardwareAddress::Ip), &mut link, Instant::ZERO);
        iface.update_ip_addrs(|a| a.push(IpCidr::new(IpAddress::v4(10, 0, 0, 1), 24)).unwrap());
        let mut sockets = SocketSet::new(vec![]);
        let mut listener = socket();
        listener.listen(PORT).unwrap();
        let listener = sockets.add(listener);
        let mut table = Listeners::new();
        let handle = table.open(OWNER, PORT, listener).unwrap();
        Host { link, iface, sockets, table, handle, now: Instant::ZERO }
    }

    pub(super) fn client(&mut self, local: u16) -> SocketHandle {
        let mut c = socket();
        c.connect(self.iface.context(), (IpAddress::v4(10, 0, 0, 1), PORT), local).unwrap();
        self.sockets.add(c)
    }

    /// A client that speaks first, as an nsh client sends its hello.
    pub(super) fn talker(&mut self, local: u16) -> SocketHandle {
        let c = self.client(local);
        self.run(Duration::from_millis(300));
        self.sockets.get_mut::<Socket>(c).send_slice(b"hello").unwrap();
        c
    }

    pub(super) fn run(&mut self, span: Duration) {
        let end = self.now + span;
        while self.now < end {
            self.now += Duration::from_millis(100);
            self.iface.poll(self.now, &mut self.link, &mut self.sockets);
            let sockets = &mut self.sockets;
            self.table.for_each_mut(|l| {
                for h in arm(l, sockets, socket) {
                    sockets.remove(h);
                }
            });
        }
    }

    pub(super) fn accept(&mut self) -> Option<SocketHandle> {
        let sockets = &self.sockets;
        self.table.get_mut(self.handle, OWNER)?.take(|h| ready(sockets.get::<Socket>(h).state()))
    }

    pub(super) fn readable(&mut self) -> bool {
        let sockets = &self.sockets;
        self.table
            .get_mut(self.handle, OWNER)
            .unwrap()
            .any_ready(|h| ready(sockets.get::<Socket>(h).state()))
    }

    pub(super) fn listener_state(&mut self) -> State {
        let h = self.table.get_mut(self.handle, OWNER).unwrap().socket;
        self.sockets.get::<Socket>(h).state()
    }

    pub(super) fn state(&self, h: SocketHandle) -> State {
        self.sockets.get::<Socket>(h).state()
    }

    pub(super) fn remote_port(&self, h: SocketHandle) -> Option<u16> {
        self.sockets.get::<Socket>(h).remote_endpoint().map(|e: IpEndpoint| e.port)
    }
}
