// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! What the window says after asking the shell to raise the trust prompt.

pub const E_PERM: i32 = -1;
pub const E_BUSY: i32 = -16;
pub const E_INVAL: i32 = -22;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Trust {
    /// The shell answered with this status.
    Said(i32),
    /// No shell holds its service, or it did not answer in time.
    Silent,
    /// The listing has no key, no printable name or an id the shell would
    /// refuse, so nothing was sent.
    Unsendable,
}

/// `t` on a listing whose developer key is not trusted here.
pub const NO_TRUSTED_KEY: &[u8] = b"no developer key of this listing is trusted here";

/// The line after asking to stop trusting a key: as for trusting it, but
/// for what the prompt asks and the key to press again.
pub fn said_untrust(trust: Trust) -> &'static [u8] {
    match trust {
        Trust::Said(0) => b"the system asks you to stop trusting its developer key",
        Trust::Said(E_BUSY) => b"another prompt is open: answer it, then press t",
        other => said(other),
    }
}

pub fn said(trust: Trust) -> &'static [u8] {
    match trust {
        Trust::Said(0) => b"the system asks you to trust its developer key",
        Trust::Said(E_BUSY) => b"another prompt is open: answer it, then press Enter",
        Trust::Said(E_PERM) => b"the system did not ask: only the Marketplace may ask it",
        Trust::Said(E_INVAL) => b"the system did not ask: it could not read the key, name or id",
        Trust::Said(_) => b"the system did not ask: the desktop refused the request",
        Trust::Silent => b"the system did not ask: the desktop did not answer",
        Trust::Unsendable => {
            b"the system did not ask: this listing has no key, printable name or usable id"
        }
    }
}
