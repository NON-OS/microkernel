//! Where a catalogue content (`nonos-<tool>`, a source recipe's program) and
//! the Debian packages it pins come from: the install medium first, then
//! the network, only for what the medium does not hold. The medium's files
//! are held to the same pins as fetched ones, the market's BLAKE3 for the
//! content and the SHA-256 its pins give each package, so bytes on the
//! medium that are not those fall through to the network and are never
//! taken. An image whose medium holds the content and every package it
//! pins installs it with no mirror and no network. Pure: tools_install.rs
//! and deb/needs.rs ask it, stick_read.rs reads the medium.

use alloc::vec::Vec;

/// Where a file came from, asked in this order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum From {
    Medium,
    Network,
}

pub const ORDER: [From; 2] = [From::Medium, From::Network];

/// The content the market pins as `pin`: the first bytes `get` gives from a
/// source of ORDER whose BLAKE3 is `pin`, and the source; None when none
/// holds it.
pub fn content(
    pin: &[u8; 32],
    mut get: impl FnMut(From) -> Option<Vec<u8>>,
) -> Option<(Vec<u8>, From)> {
    ORDER
        .iter()
        .find_map(|s| get(*s).filter(|b| blake3::hash(b).as_bytes() == pin).map(|b| (b, *s)))
}

/// A package from the medium, when its bytes have the SHA-256 its pin
/// gives (`sha256` hashes); None sends it to the network.
pub fn package(
    want: &[u8; 32],
    got: Option<Vec<u8>>,
    sha256: impl Fn(&[u8]) -> [u8; 32],
) -> Option<Vec<u8>> {
    got.filter(|b| &sha256(b) == want)
}

/// Whether a closure needs a mirror: when the medium holds not every one of
/// its packages (`held` says, one a package).
pub fn needs_mirror(mut held: impl Iterator<Item = bool>) -> bool {
    !held.all(|h| h)
}

/// The name a pool file has on the medium: its last part, a plain name, or
/// None for one that is not.
pub fn medium_name(pool_file: &str) -> Option<&str> {
    let name = pool_file.rsplit('/').next()?;
    let plain = !name.is_empty() && name != "." && name != ".." && !name.contains('\0');
    plain.then_some(name)
}
