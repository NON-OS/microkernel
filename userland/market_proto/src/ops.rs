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

//! The operations the market capsule serves.

pub const OP_LOAD_INDEX: u16 = 1;
pub const OP_LIST_APPS: u16 = 2;
pub const OP_GET_APP: u16 = 3;
pub const OP_GET_RELEASE: u16 = 4;
pub const OP_INSTALL_READY: u16 = 5;
pub const OP_HEALTHCHECK: u16 = 6;
pub const OP_GET_COMMERCE: u16 = 7;
/// The box a Linux release is sold with, for the install of the init (I-C5).
pub const OP_GET_LINUX_POLICY: u16 = 8;
/// The logo of a listing, checked against the BLAKE3 its signed entry names.
pub const OP_GET_LOGO: u16 = 9;
/// A one-entry index a developer signed on this machine (`nonos dev
/// publish`), listed apart from the operator catalogue.
pub const OP_PUBLISH_LOCAL: u16 = 10;
/// The person trusts a local developer key: its 32 bytes. Taken only from
/// the desktop shell, which asks the person first.
pub const OP_TRUST_LOCAL: u16 = 11;
/// An NRV1 review read from another machine (abi/review.md). Taken only
/// from the City, which carries reviews between machines over the Agora.
pub const OP_PUT_REVIEW: u16 = 12;
/// The reviews kept for a listing, as `reviews_answer` lays out.
pub const OP_GET_REVIEWS: u16 = 13;
/// The one service that may put a review read from another machine.
pub const REVIEW_PEER: &[u8] = b"app.city";
/// A review the person wrote and confirmed here, signed by the market.
pub const OP_WRITE_REVIEW: u16 = 14;
/// The one service that may ask for a review written here: the shell, which
/// asks the person in its own prompt first.
pub const REVIEW_WRITER: &[u8] = b"desktop_shell";
/// The reviews written here, a page at a time, for the City only to carry
/// to the machines it meets (share.rs).
pub const OP_SHARE_REVIEWS: u16 = 15;
/// Whether bonded machines rebuilt the package of a release to its exact
/// bytes, as NoxReleaseRegistry says (rebuilt.rs); the body is `ready_body`.
pub const OP_GET_REBUILT: u16 = 16;
/// The person stops trusting a local developer key: taken only from the
/// desktop shell, which asks the person first, as for OP_TRUST_LOCAL.
pub const OP_UNTRUST_LOCAL: u16 = 17;
/// The validator a release of a trusted local key names: the person, on this
/// machine, not the marketplace operator.
pub const LOCAL_VALIDATOR: &str = "this machine";
