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

//! What the status strip says when a change could not be stored, in the
//! words a person reads: what did not happen, and which side said so.

use super::error::IpcError;

/// The status strip's words for a change the policy service did not store.
pub fn save_report(err: IpcError) -> &'static [u8] {
    match err {
        IpcError::NotFound => b"Not saved: the policy service is not running",
        IpcError::SendFailed => b"Not saved: the policy service could not be reached",
        IpcError::RecvTimeout => b"Not saved: the policy service did not answer",
        IpcError::Status(_) => b"Not saved: the policy service refused the change",
        IpcError::ShortReply | IpcError::BadHeader | IpcError::KindMismatch => {
            b"Not saved: the policy service's answer could not be read"
        }
    }
}
