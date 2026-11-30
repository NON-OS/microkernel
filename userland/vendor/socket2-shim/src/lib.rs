#![feature(nonos_fd_seam)]
// socket2 0.6 for NONOS: real sockets over the net.sockets service.
//
// A Socket is a descriptor in std's NONOS table backed by a net.sockets
// handle, the same objects std::net and mio's NONOS backend use, so a Socket
// converts into a std or mio socket and back without a copy. Creation, bind,
// listen, connect (blocking, or started without waiting when nonblocking) and
// accept are the service's own operations. IPv4 only, as the stack is.
//
// Options say what the stack does. TCP sends as soon as the window allows, so
// "no delay" is always on; it sends no keepalives, has no tunable buffers and
// no lingering close. Setting an option to the stack's own behaviour succeeds;
// asking for anything else is Unsupported, never silently accepted.
//
// This is NONOS's socket2, patched in only for target_vendor = "nonos"; every
// other target uses the upstream crate.

use std::fmt;
use std::io;
use std::net::SocketAddr;

mod keepalive;
mod options;
mod sk;
mod socket;

pub use keepalive::TcpKeepalive;
pub use socket::{SockRef, Socket};

fn unsupported<T>(what: &'static str) -> io::Result<T> {
    Err(io::Error::new(io::ErrorKind::Unsupported, what))
}

/// Communication domain (address family).
#[derive(Copy, Clone, PartialEq, Eq)]
pub struct Domain(i32);

impl Domain {
    pub const IPV4: Domain = Domain(2);
    pub const IPV6: Domain = Domain(10);
    pub const UNIX: Domain = Domain(1);

    pub const fn for_address(address: SocketAddr) -> Domain {
        match address {
            SocketAddr::V4(_) => Domain::IPV4,
            SocketAddr::V6(_) => Domain::IPV6,
        }
    }
}

impl From<i32> for Domain {
    fn from(d: i32) -> Domain {
        Domain(d)
    }
}
impl From<Domain> for i32 {
    fn from(d: Domain) -> i32 {
        d.0
    }
}
impl fmt::Debug for Domain {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Domain").field("0", &self.0).finish()
    }
}

/// Communication type (stream vs datagram).
#[derive(Copy, Clone, PartialEq, Eq)]
pub struct Type(i32);

impl Type {
    pub const STREAM: Type = Type(1);
    pub const DGRAM: Type = Type(2);

    pub const fn nonblocking(self) -> Type {
        self
    }
    pub const fn cloexec(self) -> Type {
        self
    }
}

impl From<i32> for Type {
    fn from(t: i32) -> Type {
        Type(t)
    }
}
impl From<Type> for i32 {
    fn from(t: Type) -> i32 {
        t.0
    }
}
impl fmt::Debug for Type {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Type").field("0", &self.0).finish()
    }
}

/// Protocol.
#[derive(Copy, Clone, PartialEq, Eq)]
pub struct Protocol(i32);

impl Protocol {
    pub const TCP: Protocol = Protocol(6);
    pub const UDP: Protocol = Protocol(17);
    pub const ICMPV4: Protocol = Protocol(1);
    pub const ICMPV6: Protocol = Protocol(58);
}

impl From<i32> for Protocol {
    fn from(p: i32) -> Protocol {
        Protocol(p)
    }
}
impl From<Protocol> for i32 {
    fn from(p: Protocol) -> i32 {
        p.0
    }
}
impl fmt::Debug for Protocol {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Protocol").field("0", &self.0).finish()
    }
}

/// A socket address. `None` where the stack does not report one: an accepted
/// connection's peer, which net.sockets does not return.
#[derive(Clone)]
pub struct SockAddr(Option<SocketAddr>);

impl SockAddr {
    pub fn as_socket(&self) -> Option<SocketAddr> {
        self.0
    }
    pub fn as_socket_ipv4(&self) -> Option<std::net::SocketAddrV4> {
        match self.0 {
            Some(SocketAddr::V4(a)) => Some(a),
            _ => None,
        }
    }
    pub fn as_socket_ipv6(&self) -> Option<std::net::SocketAddrV6> {
        match self.0 {
            Some(SocketAddr::V6(a)) => Some(a),
            _ => None,
        }
    }
    pub fn domain(&self) -> Domain {
        match self.0 {
            Some(SocketAddr::V6(_)) => Domain::IPV6,
            _ => Domain::IPV4,
        }
    }
    pub fn is_ipv4(&self) -> bool {
        matches!(self.0, Some(SocketAddr::V4(_)))
    }
    pub fn is_ipv6(&self) -> bool {
        matches!(self.0, Some(SocketAddr::V6(_)))
    }
    fn unknown() -> SockAddr {
        SockAddr(None)
    }
}

impl From<SocketAddr> for SockAddr {
    fn from(addr: SocketAddr) -> SockAddr {
        SockAddr(Some(addr))
    }
}
impl fmt::Debug for SockAddr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SockAddr").finish()
    }
}
