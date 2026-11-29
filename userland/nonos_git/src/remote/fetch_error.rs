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
//! Why a fetch did not complete.

use crate::repo::RepoError;
use crate::transport::TransportError;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FetchError {
    /// The exchange with the remote failed or was not understood.
    Transport(TransportError),
    /// The repository here could not be read or written.
    Repo(RepoError),
    /// The remote does not have the branch asked for.
    NoSuchBranch,
    /// The request needs a capability the remote did not advertise.
    Unsupported,
    /// The pack arrived but does not hold what was asked for, or leaves a
    /// commit without the objects it names.
    Incomplete,
}

impl From<TransportError> for FetchError {
    fn from(e: TransportError) -> FetchError {
        FetchError::Transport(e)
    }
}

impl From<RepoError> for FetchError {
    fn from(e: RepoError) -> FetchError {
        FetchError::Repo(e)
    }
}
