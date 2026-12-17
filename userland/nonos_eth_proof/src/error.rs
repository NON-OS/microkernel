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

//! Why a proof was refused. Each is final: a proof that fails is never
//! read as absent, so a node cannot hide a value by sending bad bytes.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ProofError {
    /// Bytes that are not one canonical RLP item.
    Rlp,
    /// A node whose hash is not the one its parent names.
    Hash,
    /// A node that is neither a branch, an extension nor a leaf.
    Node,
    /// A path that runs past the 64 nibbles of a key.
    Path,
    /// A proof with more nodes than the walk used, or too many to walk.
    Length,
    /// A leaf value that is not an account or a storage word.
    Value,
}
