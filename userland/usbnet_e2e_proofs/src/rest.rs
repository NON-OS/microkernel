// NONOS Operating System (AGPL-3.0-or-later)
//! Stand-ins for the parts of net.core that the mounted files name and no
//! lease needs: the tables of its clients, empty here.

pub mod handles {
    pub fn forget_all() {}
}

pub mod listeners {
    use smoltcp::iface::SocketSet;

    pub fn arm(_sockets: &mut SocketSet<'static>) {}
    pub fn forget_all() {}
}

pub mod udp_ports {
    pub fn forget_all() {}
}

pub mod server {
    pub mod handlers {
        pub mod dhcp_status {
            use crate::state;

            /// The state byte alone: 3 bound, 1 not yet.
            pub fn encode_body(body: &mut [u8; 22]) {
                body[0] = if state::lease().is_some_and(|l| l.bound) { 3 } else { 1 };
            }
        }
    }
}
