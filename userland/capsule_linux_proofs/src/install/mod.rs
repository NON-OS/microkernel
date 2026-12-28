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

//! The pure parsers of the installer, included from the capsule.

pub mod auth;

#[path = "../../../capsule_linux/src/linux/install/place/admit.rs"]
pub mod admit;

#[path = "../../../capsule_linux/src/linux/install/http_reply.rs"]
pub mod http_reply;

/* Which path a mirror said it does not have, beside the reply reading it uses. */
#[path = "."]
pub mod http {
    #[path = "../../../capsule_linux/src/linux/install/http/gone.rs"]
    pub mod gone;
}

/* How a mirror is named and asked, and how its reply is read off a stream
 * through the chosen network: the decisions, without the stream. */
#[path = "../../../capsule_linux/src/linux/install/mirror.rs"]
pub mod mirror;

// The check of the market asks the tiers table, which the models module mounts.
pub(crate) use crate::models::apps;
pub mod market;
#[path = "../../../capsule_linux/src/linux/install/proof_names.rs"]
pub mod proof_names;
#[path = "../../../capsule_linux/src/linux/install/route_read/mod.rs"]
pub mod route_read;

#[path = "../../../capsule_linux/src/linux/install/pkg.rs"]
pub mod pkg;
#[path = "../../../capsule_linux/src/linux/install/tools.rs"]
pub mod tools;

#[path = "../../../capsule_linux/src/linux/install/hex.rs"]
pub mod hex;
#[path = "../../../capsule_linux/src/linux/install/index.rs"]
pub mod index;
#[path = "../../../capsule_linux/src/linux/install/index_age.rs"]
pub mod index_age;
#[cfg(test)]
mod index_age_tests;
#[path = "../../../capsule_linux/src/linux/install/index_find.rs"]
pub mod index_find;
#[path = "../../../capsule_linux/src/linux/install/install_if.rs"]
pub mod install_if;

pub mod deb;
pub mod pacman;
pub mod pgp;

#[path = "../../../capsule_linux/src/linux/install/manifest/mod.rs"]
pub mod manifest;
#[path = "../../../capsule_linux/src/linux/install/member/mod.rs"]
pub mod member;
/* The writer of the link table, which only the tests here call. */
#[cfg(test)]
#[path = "../../../capsule_linux/src/linux/install/place_links/mod.rs"]
pub mod place_links;
#[cfg(test)]
mod place_links_more_tests;
#[cfg(test)]
mod place_links_tests;

/* Where an image install takes its chunks from: kept ones first, a mirror
 * only for what is missing. */
#[path = "../../../capsule_linux/src/linux/install/image/local.rs"]
pub mod image_local;
#[cfg(test)]
mod image_local_tests;

/* Where a catalogue content and the Debian packages it pins come from: the
 * install medium first, held to the same pins, a mirror only for what it
 * does not hold. */
#[path = "../../../capsule_linux/src/linux/install/stick.rs"]
pub mod stick;
#[cfg(test)]
mod stick_tests;

mod escrow_files;
#[cfg(test)]
pub mod image_list;
mod tar_files;
#[path = "../../../capsule_linux/src/linux/install/unpacked.rs"]
pub mod unpacked;
pub use escrow_files::*;
pub use tar_files::*;

/* The line a partial uninstall says. */
#[cfg(test)]
#[path = "../../../capsule_linux/src/linux/install/remove/left.rs"]
mod remove_left;
#[cfg(test)]
mod remove_left_tests;
