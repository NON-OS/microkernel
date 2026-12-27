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

//! Where Debian packages come from, fixed when the image is built. An image
//! built without a mirror has none: no address or suite is guessed.
//!
//! NONOS_DEB_MIRROR is a.b.c.d:port, NONOS_DEB_HOST the Host line,
//! NONOS_DEB_ROOT the archive's path (`/kali`), NONOS_DEB_SUITE the suite
//! (`kali-rolling`), NONOS_DEB_COMPONENTS the components, comma-separated.
//! NONOS_DEB_KEPT, name:port, is the dated archive under the same root that
//! keeps the files a listing pins (pools.rs).
//! A development build dials the host's relay for the archive, asked by the
//! archive's name (mirror.rs, dialled).

use alloc::format;
use alloc::vec::Vec;

use super::super::http::get_as;

pub struct Source {
    at: &'static str,
    port: u16,
    host: &'static str,
    root: &'static str,
    pub suite: &'static str,
}

pub fn source() -> Option<Source> {
    let at = option_env!("NONOS_DEB_MIRROR")?;
    let (at, port) = at.rsplit_once(':').unwrap_or((at, "80"));
    let host = option_env!("NONOS_DEB_HOST")?;
    let (root, suite) = (option_env!("NONOS_DEB_ROOT")?, option_env!("NONOS_DEB_SUITE")?);
    // Asked by the archive's own name wherever it is dialled.
    let (at, port) = super::super::mirror::dialled(at, port.parse().ok()?);
    Some(Source { at, port, host, root, suite })
}

/// The dated archive, asked by its own name, or None for an image built
/// without one: then a pinned file comes from the mirror alone.
pub fn kept() -> Option<Source> {
    let at = option_env!("NONOS_DEB_KEPT")?;
    let (name, port) = at.rsplit_once(':').unwrap_or((at, "80"));
    let root = option_env!("NONOS_DEB_ROOT")?;
    let (at, port) = super::super::mirror::dialled(name, port.parse().ok()?);
    Some(Source { at, port, host: name, root, suite: "" })
}

pub fn components() -> impl Iterator<Item = &'static str> {
    option_env!("NONOS_DEB_COMPONENTS").unwrap_or("main").split(',').filter(|c| !c.is_empty())
}

impl Source {
    /// The mirror's name, or its address on the local network.
    pub fn at(&self) -> &'static str {
        self.at
    }

    /// A path under the archive root: `dists/...` or a pool file name.
    pub fn get(&self, path: &str) -> Option<Vec<u8>> {
        get_as(self.at, self.port, self.host, &format!("{}/{path}", self.root))
    }
}
