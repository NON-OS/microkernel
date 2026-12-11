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

//! ML-DSA-65 over PQClean: the FFI, sizes, key and signature types,
//! key generation and signing, and verification run on a dedicated stack.

mod api;
mod constants;
mod drawn;
mod ffi;
mod types;
mod verify_stack;

pub use api::{
    ml_dsa_65_deserialize_public_key, ml_dsa_65_deserialize_secret_key,
    ml_dsa_65_deserialize_signature, ml_dsa_65_serialize_public_key,
    ml_dsa_65_serialize_secret_key, ml_dsa_65_serialize_signature, ml_dsa_65_verify,
    ml_dsa_65_verify_bytes,
};
pub use constants::{PARAM_NAME, PUBLICKEY_BYTES, SECRETKEY_BYTES, SIGNATURE_BYTES};
pub use drawn::{ml_dsa_65_keypair, ml_dsa_65_sign};
pub use types::{
    MlDsa65Error, MlDsa65KeyPair, MlDsa65PublicKey, MlDsa65SecretKey, MlDsa65Signature,
};
