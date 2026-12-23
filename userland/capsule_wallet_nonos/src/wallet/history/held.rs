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

//! What the window holds of the history, beside the ledger of what it sent.

use alloc::vec::Vec;

use super::book::Amiss;
use super::file::Span;
use super::reading::Reading;
use super::seen::Seen;
use crate::wallet::send::sent::{Act, Payee};

/// Where the list stands with the disk.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub enum Kept {
    /// Nothing was written or read yet.
    #[default]
    Unsaid,
    /// On the disk, as shown.
    Disk,
    /// This boot keeps nothing.
    Nothing,
    /// The disk or the keyring did not take the last change.
    Failed,
}

#[derive(Clone, Default)]
pub struct Held {
    /// The number of the last file written, as the account file holds it.
    pub mark: u64,
    /// The file was read, or there was none to read.
    pub open: bool,
    pub amiss: Option<Amiss>,
    pub seen: Vec<Seen>,
    pub spans: Vec<Span>,
    /// Rows dropped to keep the list at its size, over its whole life.
    pub dropped: u32,
    /// When it was last forgotten (`Rows::since`).
    pub since: u64,
    /// Older arrivals in the pool the shield no longer lists.
    pub unlisted: u32,
    /// Sent by another wallet this window held before: never written here.
    pub others: Vec<[u8; 32]>,
    pub kept: Kept,
    /// Token payments being read back from the chain (`reading`), and why
    /// the last reading ended early.
    pub reading: Option<Reading>,
    pub said: Option<&'static str>,
    /// The last write is still owed.
    pub owed: bool,
    /// A payment the disk would not note down, and the person was told so:
    /// the same one signed again goes without a row on the disk.
    pub told: Option<(Act, u8, u128, Payee)>,
    /// The rows as last written, so the same ones are not written twice.
    pub last: Vec<u8>,
    /// "Forget the history" was pressed once.
    pub asked: bool,
}
