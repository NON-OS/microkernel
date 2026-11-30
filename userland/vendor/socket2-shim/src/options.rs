// Socket options, shared by Socket and SockRef. Each one says what the NONOS
// stack does: setting it to that succeeds, anything else is Unsupported.

macro_rules! socket_options {
    () => {
        pub fn set_nodelay(&self, nodelay: bool) -> io::Result<()> {
            self.set_tcp_nodelay(nodelay)
        }
        pub fn nodelay(&self) -> io::Result<bool> {
            Ok(true)
        }
        /// The stack never holds back a small segment: no delay is always on.
        pub fn set_tcp_nodelay(&self, nodelay: bool) -> io::Result<()> {
            if nodelay { Ok(()) } else { crate::unsupported("the NONOS TCP stack has no Nagle delay to enable") }
        }
        pub fn tcp_nodelay(&self) -> io::Result<bool> {
            Ok(true)
        }
        pub fn set_keepalive(&self, keepalive: bool) -> io::Result<()> {
            if keepalive { crate::unsupported("the NONOS TCP stack sends no keepalives") } else { Ok(()) }
        }
        pub fn keepalive(&self) -> io::Result<bool> {
            Ok(false)
        }
        pub fn set_tcp_keepalive(&self, _params: &crate::TcpKeepalive) -> io::Result<()> {
            crate::unsupported("the NONOS TCP stack sends no keepalives")
        }
        pub fn set_reuse_address(&self, reuse: bool) -> io::Result<()> {
            if reuse { crate::unsupported("net.sockets has no address reuse") } else { Ok(()) }
        }
        pub fn reuse_address(&self) -> io::Result<bool> {
            Ok(false)
        }
        pub fn set_reuse_port(&self, reuse: bool) -> io::Result<()> {
            if reuse { crate::unsupported("net.sockets has no port reuse") } else { Ok(()) }
        }
        pub fn reuse_port(&self) -> io::Result<bool> {
            Ok(false)
        }
        pub fn set_send_buffer_size(&self, _size: usize) -> io::Result<()> {
            crate::unsupported("net.sockets buffer sizes are fixed")
        }
        pub fn send_buffer_size(&self) -> io::Result<usize> {
            crate::unsupported("net.sockets does not report its buffer sizes")
        }
        pub fn set_recv_buffer_size(&self, _size: usize) -> io::Result<()> {
            crate::unsupported("net.sockets buffer sizes are fixed")
        }
        pub fn recv_buffer_size(&self) -> io::Result<usize> {
            crate::unsupported("net.sockets does not report its buffer sizes")
        }
        pub fn set_linger(&self, linger: Option<Duration>) -> io::Result<()> {
            match linger {
                None => Ok(()),
                Some(_) => crate::unsupported("the NONOS TCP stack has no lingering close"),
            }
        }
        pub fn linger(&self) -> io::Result<Option<Duration>> {
            Ok(None)
        }
        pub fn set_tcp_quickack(&self, _quickack: bool) -> io::Result<()> {
            crate::unsupported("the NONOS TCP stack has no delayed-ACK control")
        }
        pub fn tcp_quickack(&self) -> io::Result<bool> {
            crate::unsupported("the NONOS TCP stack has no delayed-ACK control")
        }
        pub fn set_tos_v4(&self, _tos: u32) -> io::Result<()> {
            crate::unsupported("net.sockets does not set the IP TOS byte")
        }
        pub fn tos_v4(&self) -> io::Result<u32> {
            Ok(0)
        }
        pub fn set_tclass_v6(&self, _tclass: u32) -> io::Result<()> {
            crate::unsupported("the NONOS network stack is IPv4 only")
        }
        pub fn tclass_v6(&self) -> io::Result<u32> {
            crate::unsupported("the NONOS network stack is IPv4 only")
        }
        pub fn bind_device(&self, interface: Option<&[u8]>) -> io::Result<()> {
            match interface {
                None => Ok(()),
                Some(_) => crate::unsupported("net.sockets does not bind to a device"),
            }
        }
        pub fn device(&self) -> io::Result<Option<std::vec::Vec<u8>>> {
            Ok(None)
        }
        /// A failed nonblocking connect's reason, from net.sockets' status
        /// record (bytes 12..16): refused, timed out or the link lost.
        pub fn take_error(&self) -> io::Result<Option<io::Error>> {
            let handle = handle_of(self.as_raw_fd())?;
            let rx = crate::sk::quick(crate::sk::OP_GETSOCKOPT, &handle.to_le_bytes(), 16)?;
            match crate::sk::u32_at(&rx, crate::sk::BODY + 12) {
                0 => Ok(None),
                code => Ok(Some(crate::sk::error(code as u16))),
            }
        }
        pub fn local_addr(&self) -> io::Result<SockAddr> {
            crate::unsupported("net.sockets does not report a socket's local address")
        }
        pub fn peer_addr(&self) -> io::Result<SockAddr> {
            crate::unsupported("net.sockets does not report a socket's peer address")
        }
        pub fn peek_sender(&self) -> io::Result<SockAddr> {
            crate::unsupported("the NONOS network stack has no peek")
        }
    };
}

pub(crate) use socket_options;
