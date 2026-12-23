// The ports a bind to port 0 tries, as std NONOS sockets choose them
// (toolchain/nonos-std transport/ephemeral.rs): net.sockets binds only the
// port it is told and refuses 0.

use std::io;

/// The dynamic port range (RFC 6335), and how many of it a bind to port 0
/// tries.
const DYNAMIC_FIRST: u32 = 49152;
const DYNAMIC_COUNT: u32 = 65536 - DYNAMIC_FIRST;
const TRIES: u32 = 64;

/// `port` itself, or for 0, TRIES ports of the dynamic range from a random
/// one, wrapping round its end. The start comes from the `RandomState` of
/// std, which NONOS seeds from the CSPRNG of the kernel.
fn ports(port: u16) -> impl Iterator<Item = u16> {
    use std::hash::BuildHasher;
    let (start, tries) = if port == 0 {
        let r = std::collections::hash_map::RandomState::new().hash_one(0u8);
        (u32::try_from(r % u64::from(DYNAMIC_COUNT)).unwrap_or(0), TRIES)
    } else {
        (0, 1)
    };
    (0..tries).filter_map(move |i| {
        if port != 0 {
            return Some(port);
        }
        let offset = start.checked_add(i)? % DYNAMIC_COUNT;
        u16::try_from(DYNAMIC_FIRST.checked_add(offset)?).ok()
    })
}

/// Binds the first port `bind` takes. Only a port in use lets the search go
/// on: a refusal by the route, or anything else, meets every port alike, as
/// `another_port_may_bind` of std says.
pub(crate) fn bind_first(port: u16, mut bind: impl FnMut(u16) -> io::Result<()>) -> io::Result<()> {
    let mut last = io::Error::new(io::ErrorKind::AddrInUse, "no free port");
    for at in ports(port) {
        match bind(at) {
            Ok(()) => return Ok(()),
            Err(e) if e.kind() == io::ErrorKind::AddrInUse => last = e,
            Err(e) => return Err(e),
        }
    }
    Err(last)
}
