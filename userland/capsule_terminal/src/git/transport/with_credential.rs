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

//! When a request is sent with a credential, and what the person is told.
//! Pure: the sending and the keyring are handed in, so every path here is
//! exercised on the host (terminal_line_proofs).

use alloc::vec::Vec;

use nonos_git::TransportError;
use nonos_gitcred::client::{authorized, Secret};

/// What the person is told when a remote wants a credential the keyring
/// did not release. Only where to act: nothing about the keyring's reason,
/// the host's answer, or the credential.
pub const WANTS_CREDENTIAL: &str = "the server wants a credential: add one for this host in the \
     Credentials panel and allow this workbench to use it";
/// What the person is told when the remote refused the one released.
pub const REFUSED_CREDENTIAL: &str =
    "the server refused the stored credential: replace it in the Credentials panel";

/// What one request came back as: a 200's body, or any other status.
pub type Sent = Result<Result<Vec<u8>, u16>, TransportError>;

/// One transfer's credential: none until a remote answers 401, then the
/// header the keyring released, asked for once.
#[derive(Default)]
pub struct Credential {
    header: Option<Secret>,
    asked: bool,
}

impl Credential {
    pub const fn new() -> Self {
        Credential { header: None, asked: false }
    }

    /// Send `request` with `send`, with this transfer's credential once it
    /// has one, and hand back the body. A 401 asks `ask` for a header, once
    /// a transfer, and sends the request again with it; a 401 to a request
    /// that carried one is the remote refusing it. `refused` is set to what
    /// the person is told when a credential was wanted or refused.
    pub fn send<S, A>(
        &mut self,
        request: &[u8],
        refused: &mut Option<&'static str>,
        mut send: S,
        ask: A,
    ) -> Result<Vec<u8>, TransportError>
    where
        S: FnMut(&[u8]) -> Sent,
        A: FnOnce() -> Option<Secret>,
    {
        if self.header.is_none() {
            let status = match send(request)? {
                Ok(body) => return Ok(body),
                Err(status) => status,
            };
            if status != 401 {
                return Err(TransportError::Status(status));
            }
            if !self.asked {
                self.asked = true;
                self.header = ask();
            }
            if self.header.is_none() {
                *refused = Some(WANTS_CREDENTIAL);
                return Err(TransportError::Status(401));
            }
        }
        let Some(header) = &self.header else { return Err(TransportError::Malformed) };
        let sent = authorized(request, header).ok_or(TransportError::Malformed)?;
        match send(sent.bytes())? {
            Ok(body) => Ok(body),
            Err(401) => {
                // Refused: never sent again this transfer.
                self.header = None;
                *refused = Some(REFUSED_CREDENTIAL);
                Err(TransportError::Status(401))
            }
            Err(status) => Err(TransportError::Status(status)),
        }
    }
}
