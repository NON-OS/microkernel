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

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LightError {
    /// A field missing, named twice or not of its type.
    Json,
    /// A Merkle branch that does not reach its root.
    Branch,
    /// A public key that is not a point of the group, or the identity.
    Key,
    /// A signature that is not a point, or does not verify.
    Signature,
    /// Fewer than two thirds of the committee signed.
    Quorum,
    /// A next committee other than the one the store already holds.
    Committee,
    /// A period the store holds no committee for.
    Period,
    /// A slot before the first fork this client reads.
    Fork,
    /// Slots out of order, or an update that is not newer.
    Order,
}
