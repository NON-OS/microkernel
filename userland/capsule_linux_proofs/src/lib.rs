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

//! The shipped source, included and exercised.
//! The personality builds for the two architectures the kernel hosts guests
//! on (nonos-ci/arch-reach/capsules.txt), so its proofs exist for those two.
#![cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]

// The network choice of the person, mapped once (nonos_route_choice).
#[path = "../../route_choice/src/choice.rs"]
pub mod route_choice;

extern crate alloc;

include!("wayland_files.rs");
mod host_doubles;
pub use host_doubles::{clamp, private};
include!("file_files.rs");

#[path = "../../capsule_linux/src/linux/net/host_body.rs"]
pub mod host_body;

/*
 * net.sockets' own reader for a connect-by-host body, mounted at the crate
 * paths it names, so the encoder of the capsule is held to the real parser.
 */
#[path = "../../capsule_net_sockets/src/protocol/errno.rs"]
pub mod protocol;
pub mod server;

#[path = "../../capsule_linux/src/linux/net/route.rs"]
pub mod route;

/* the files of nonos_route_link, at the crate root (route_link_files.rs). */
include!("route_link_files.rs");

/*
 * the operations of net.anon, statuses and END reasons, which the capsule
 * client of its handle front is held to.
 */
#[path = "../../capsule_net_anon/src/stream/end.rs"]
pub mod anon_server_end;
#[path = "../../capsule_net_anon/src/protocol/errno.rs"]
pub mod anon_server_errno;
#[path = "../../capsule_net_anon/src/protocol/ops.rs"]
pub mod anon_server_ops;

#[path = "../../capsule_linux/src/linux/applets.rs"]
pub mod applets;
#[path = "../../capsule_linux/src/linux/file/private/rule.rs"]
pub mod private_rule;

/* The box a guest runs in: its policy, its identity, what it allows. */
pub mod app;

/* `linux --box`: its presets, what it refused, and its report. */
pub mod boxed;

pub mod calls;
pub mod console;
/* The call rules, at the crate paths they name in the capsule. */
pub mod linux;
pub mod models;
pub use calls::{exec_shebang, sigframe, sigframe_arm64, sigframe_build, sigframe_read, sigtimer};

#[cfg(any(test, fuzzing))]
pub mod image;

/// The parsers of the installer, which read bytes fetched off a network.
pub mod install;

/// The link of the sealed diagnostic chain.
#[path = "../../capsule_linux/src/linux/serve/trace_link.rs"]
pub mod trace_link;

/// An arm64 guest call numbers as the x86_64 ones the personality serves.
#[path = "../../capsule_linux/src/linux/abi/arm64/mod.rs"]
pub mod arm64_numbers;

#[cfg(test)]
mod tests;

/// The home of a family, seeded once: the rule over any place to write it.
#[path = "../../capsule_linux/src/linux/file/private/seed_rule.rs"]
pub mod seed_rule;

/// The home of a family, made and taken away: the rule over any store.
#[path = "../../capsule_linux/src/linux/file/private/home_rule.rs"]
pub mod home_rule;

/// What a person reads when a program does not start.
#[path = "../../capsule_linux/src/linux/start_words.rs"]
pub mod start_words;

/// The permission bits of a file, given or by where it lies.
#[path = "../../capsule_linux/src/linux/file/held/modes.rs"]
pub mod modes;

/// The toolchain images, and whether a run of one starts what it makes.
#[path = "../../capsule_linux/src/linux/app/home_listings.rs"]
pub mod home_listings;
#[path = "../../capsule_linux/src/linux/app/made_here.rs"]
pub mod made_here;

/// Why a program was not proved, a sentence for each refusal.
#[path = "../../capsule_linux/src/linux/attest_words.rs"]
pub mod attest_words;

// The caches of GTK: the image precomputed member, or the /tmp of this run.
#[path = "../../capsule_linux/src/linux/gtk_prep/needs.rs"]
pub mod gtk_needs;
#[cfg(test)]
mod gtk_needs_tests;
#[path = "../../capsule_linux/src/linux/gtk_prep/shipped.rs"]
pub mod gtk_shipped;
#[cfg(test)]
mod gtk_shipped_tests;
