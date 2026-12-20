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

//! `TlsEntry`: where a gateway holds client sessions over TLS, and the name
//! its certificate must carry.
//!
//! The name is never resolved: the gateway is dialled at its address, and
//! the name only says what the certificate chain is checked against. It is
//! kept whole or not at all, so a gateway whose name does not fit is not
//! dialled over TLS rather than checked against part of its name.

/// The longest gateway host name kept for TLS.
pub const TLS_HOST_MAX: usize = 96;

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct TlsEntry {
    pub host: [u8; TLS_HOST_MAX],
    pub len: u8,
    pub port: u16,
}

impl TlsEntry {
    /// An entry for a compiled list. Evaluated where the list is built, so a
    /// name too long to keep stops the build rather than a running capsule.
    pub const fn named(host: &str, port: u16) -> Self {
        let bytes = host.as_bytes();
        assert!(bytes.len() <= TLS_HOST_MAX, "a compiled gateway name too long to keep");
        let mut out = [0u8; TLS_HOST_MAX];
        let mut i = 0;
        while i < bytes.len() {
            out[i] = bytes[i];
            i += 1;
        }
        Self { host: out, len: bytes.len() as u8, port }
    }

    pub fn host(&self) -> &[u8] {
        &self.host[..usize::from(self.len)]
    }
}
