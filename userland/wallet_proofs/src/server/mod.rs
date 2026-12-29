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

//! The keyring's `server` modules the words check names, from capsule source.

/// One request answered, and both buffers wiped after the reply.
#[cfg(test)]
#[path = "../../../capsule_keyring/src/server/answer.rs"]
pub mod answer;
/// The keyring's EIP-1559 field builder, held to an encoding written apart.
#[cfg(test)]
pub mod eip1559;
/// The key of the history a wallet keeps.
#[cfg(test)]
#[path = "../../../capsule_keyring/src/server/history_key.rs"]
pub mod history_key;
/// The kept homes' keys as the keyring holds them, with no I/O.
#[cfg(test)]
pub mod home;
/// The lock screen's verifier as the keyring keeps it, with no I/O.
#[cfg(test)]
#[path = "../../../capsule_keyring/src/lock/keeper.rs"]
pub mod lock_keeper;
/// Making a wallet: the slices of the look for its words, and one request.
#[path = "../../../capsule_keyring/src/server/new_wallet.rs"]
pub mod new_wallet;
#[path = "../../../capsule_keyring/src/server/new_words.rs"]
pub mod new_words;
/// The keyring's wire types, and the ops it retired.
pub mod protocol;
/// The keyring's RLP encoders, which its transactions are built from.
#[cfg(test)]
#[path = "../../../capsule_keyring/src/server/rlp/mod.rs"]
pub mod rlp;
#[path = "../../../capsule_keyring/src/roots/kept.rs"]
pub mod roots_kept;
#[path = "../../../capsule_keyring/src/server/secp.rs"]
pub mod secp;
/// Restoring the wallet a backup file held.
#[path = "../../../capsule_keyring/src/server/take_backup.rs"]
pub mod take_backup;
/// The keyring's typed-data allowlist and the checks around it.
#[path = "../../../capsule_keyring/src/server/typed/mod.rs"]
pub mod typed;
#[cfg(test)]
#[path = "../../../capsule_keyring/src/server/wipe.rs"]
mod wipe;
/// The addresses a look for used accounts asks for.
#[cfg(test)]
#[path = "../../../capsule_keyring/src/server/words_addresses.rs"]
pub mod words_addresses;
#[path = "../../../capsule_keyring/src/server/words_own.rs"]
pub mod words_own;
