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

//! The secrets of one stage of a connection's keys, and the wipe they get.

use super::super::digest::{Hash, MAX};

/// The base and the two traffic secrets are the suite's hash long, and are
/// read only through `len`: the bytes past it are zero and never a secret.
#[derive(Clone, PartialEq, Eq)]
pub struct Secrets {
    handshake_secret: [u8; MAX],
    client_secret: [u8; MAX],
    server_secret: [u8; MAX],
    len: usize,
    pub client_key: [u8; 32],
    pub client_iv: [u8; 12],
    pub server_key: [u8; 32],
    pub server_iv: [u8; 12],
}

impl Secrets {
    /// The block for `hash`, all zero.
    pub fn new(hash: Hash) -> Self {
        Secrets {
            handshake_secret: [0; MAX],
            client_secret: [0; MAX],
            server_secret: [0; MAX],
            len: hash.out_len(),
            client_key: [0; 32],
            client_iv: [0; 12],
            server_key: [0; 32],
            server_iv: [0; 12],
        }
    }

    /// The stage's base: the handshake secret, or the master secret.
    pub fn handshake_secret(&self) -> &[u8] {
        &self.handshake_secret[..self.len]
    }

    pub fn client_secret(&self) -> &[u8] {
        &self.client_secret[..self.len]
    }

    pub fn server_secret(&self) -> &[u8] {
        &self.server_secret[..self.len]
    }

    /// Write a stage's base and traffic secrets, each the hash's length, in
    /// place; false, with nothing written, for any other length.
    pub fn set(&mut self, base: &[u8], client: &[u8], server: &[u8]) -> bool {
        let n = self.len;
        if base.len() != n || client.len() != n || server.len() != n {
            return false;
        }
        self.handshake_secret[..n].copy_from_slice(base);
        self.client_secret[..n].copy_from_slice(client);
        self.server_secret[..n].copy_from_slice(server);
        true
    }

    /// The two traffic secrets to read, and the keys and IVs to write from
    /// them, borrowed apart so nothing is copied out to derive them.
    pub fn keys_mut(&mut self) -> Keys<'_> {
        let n = self.len;
        Keys {
            client_secret: &self.client_secret[..n],
            server_secret: &self.server_secret[..n],
            client_key: &mut self.client_key,
            client_iv: &mut self.client_iv,
            server_key: &mut self.server_key,
            server_iv: &mut self.server_iv,
        }
    }

    /// The base, and the two traffic secrets to write from it.
    pub fn split_mut(&mut self) -> (&mut [u8], &mut [u8], &mut [u8]) {
        let n = self.len;
        (
            &mut self.handshake_secret[..n],
            &mut self.client_secret[..n],
            &mut self.server_secret[..n],
        )
    }
}

/// A stage's traffic secrets beside the keys and IVs made from them.
pub struct Keys<'a> {
    pub client_secret: &'a [u8],
    pub server_secret: &'a [u8],
    pub client_key: &'a mut [u8; 32],
    pub client_iv: &'a mut [u8; 12],
    pub server_key: &'a mut [u8; 32],
    pub server_iv: &'a mut [u8; 12],
}

impl Drop for Secrets {
    fn drop(&mut self) {
        for secret in [&mut self.handshake_secret, &mut self.client_secret, &mut self.server_secret]
        {
            wipe(secret);
        }
        wipe(&mut self.client_key);
        wipe(&mut self.server_key);
        wipe(&mut self.client_iv);
        wipe(&mut self.server_iv);
        // The length is no secret, but the block is left all zero, as a
        // check that reads it after the drop finds it.
        // SAFETY: `self.len` is a valid, exclusive place being dropped.
        unsafe { core::ptr::write_volatile(&mut self.len, 0) };
    }
}

/// Zeros that the optimiser may not drop.
pub fn wipe(bytes: &mut [u8]) {
    for byte in bytes.iter_mut() {
        // SAFETY: `byte` is a valid, exclusive reference; the volatile store
        // is what keeps a key from outliving its use.
        unsafe { core::ptr::write_volatile(byte, 0) };
    }
    core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
}
