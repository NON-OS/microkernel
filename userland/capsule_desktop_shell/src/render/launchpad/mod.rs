// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The Launchpad: a full-screen grid of every desktop app and installed tool,
//! opened from the dock. Drawing and hit-testing live here; the click action
//! that launches a tile and dismisses the overlay lives in the server layer.

#[cfg(feature = "desktop-dock")]
mod cells;
#[cfg(feature = "desktop-dock")]
mod dots;
#[cfg(feature = "desktop-dock")]
mod find;
pub(crate) mod gen_icon;
#[cfg(feature = "desktop-dock")]
mod grid;
#[cfg(feature = "desktop-dock")]
mod hit;
#[cfg(feature = "desktop-dock")]
mod paint;
#[cfg(feature = "desktop-dock")]
mod search;
#[cfg(feature = "desktop-dock")]
mod tile;
#[cfg(feature = "desktop-dock")]
mod tool_icons;
#[cfg(feature = "desktop-dock")]
mod view;

#[cfg(feature = "desktop-dock")]
pub(crate) use dots::{hit as dots_hit, tabs_lit};
#[cfg(feature = "desktop-dock")]
pub use hit::{hit_target, Target};
#[cfg(feature = "desktop-dock")]
pub use paint::paint_launchpad;
#[cfg(feature = "desktop-dock")]
pub(crate) use search::hit as search_hit;
#[cfg(feature = "desktop-dock")]
pub(crate) use view::{page_cols, page_slice, pages, rebuild};
