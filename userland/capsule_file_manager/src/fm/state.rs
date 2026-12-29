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

extern crate alloc;

use alloc::{string::String, vec::Vec};

use super::clipboard::Clip;
use super::entries::Entry;
use super::favorites::Favorites;
use super::prefs::Prefs;
use super::preview::Preview;
use super::screen::Screen;
use super::undo::UndoStack;

#[path = "state/kinds.rs"]
mod kinds;

pub use kinds::{Mode, PromptKind, SortMode, ViewKind};

pub struct State {
    pub owner_pid: u32,
    pub prefix: String,
    pub all: Vec<Entry>,
    // The folder `all` was listed from, and the vfs client's reason the last
    // listing of `prefix` failed. A failed listing is drawn as one, never as
    // an empty folder, and never over the entries of the folder before it.
    pub listed: String,
    pub load_error: Option<&'static str>,
    // Whether the tags, favourites and preferences were read from the store.
    // Until they are, nothing is written back over them: a store that did
    // not answer at open would otherwise have them replaced by the defaults
    // when the window closed.
    pub meta_loaded: bool,
    pub entries: Vec<Entry>,
    pub cursor: usize,
    // Index of the first entry drawn, so long directories scroll instead of
    // clipping the rows that fall past the window.
    pub scroll: usize,
    pub preview: Option<Preview>,
    pub status: &'static [u8],
    pub mode: Mode,
    pub input: String,
    pub filter: String,
    pub sort_mode: SortMode,
    pub selected: Vec<String>,
    pub clipboard: Vec<Clip>,
    // Live layout geometry, recomputed each paint from the window size so scroll
    // clamping and click-to-row stay consistent with what is drawn.
    pub view_rows: usize,
    pub row_top: u32,
    pub row_h: u32,
    // Grid presentation and its live column count, recomputed each paint so a
    // click maps to the same cell that was drawn.
    pub view: ViewKind,
    pub grid_cols: u32,
    // Width of the surface the last frame was painted into. The header's control
    // strip is right-aligned, so its hit-test has no PaintBuffer to ask and must
    // read the same width the painter used or every control drifts on a resize.
    pub win_w: u32,
    // Height of that same surface, for the stacked screens whose hit-test has to
    // clip to the same bottom the painter did.
    pub win_h: u32,
    // The vfs walk behind the info panel's directory rows, keyed by the path it
    // describes. Paint must never block on IPC, so the walk runs once per cursor
    // path and a refresh drops it; `None` inside the pair is a cached failure.
    pub dir_info: Option<super::info_cache::DirWalk>,
    // Store occupancy as the vfs reports it: (files, bytes_used, max_files).
    // Read once per refresh, like `dir_info`, because the sidebar's drive card
    // draws every frame and paint must never block on IPC.
    pub usage: Option<(u32, u64, u32)>,
    // The store's byte budget and what of it is free, read with `usage`;
    // None from a vfs that sends neither. Free at 0 is the drive full.
    pub space: Option<(u64, u64)>,
    pub tags: super::tags::TagMap,
    /// Whether this start keeps what the person asks to keep; the band's
    /// Keep and Remove from disk draw shut when it does not.
    pub keeps: bool,
    /// The files of the folder shown that the disk keeps, by name (keep.rs).
    pub kept: alloc::collections::BTreeMap<
        alloc::string::String,
        nonos_app_skeleton::clients::vfs::KeptAs,
    >,
    pub tag_filter: String,
    // Which top-level surface is drawn, and the persisted sidecar state the
    // surfaces read: pinned paths, saved preferences, and the in-memory
    // inverse stack behind the Undo control.
    pub screen: Screen,
    pub favorites: Favorites,
    pub prefs: Prefs,
    pub undo: UndoStack,
    // The folders Back went up out of, for Forward to go down into again.
    pub trail: super::nav_trail::Trail,
    // Search surface: the live query and its hits as (kind, line, path), where
    // line is the 1-based match line for a content hit and 0 otherwise.
    pub query: String,
    pub hits: Vec<(u32, u32, String)>,
    // The active filetype chip on each filtering surface; `None` is the All
    // chip. Only kinds the data actually holds are ever offered, so a filter can
    // never select an empty list.
    pub hit_filter: Option<super::filetype::Kind>,
    pub recents_filter: Option<super::filetype::Kind>,
    // Journal entries as (millis, path), newest first, grouped by the Recents
    // and Home surfaces.
    pub recents: Vec<(u64, String)>,
    // The page of the key help on screen, from 0: a help taller than the
    // window at a large text size runs over pages, which Space turns.
    pub help_page: usize,
    // One cached `dirstat` walk per store prefix the Home cards state a figure
    // for, keyed by that prefix. Taken while Home is showing and dropped by a
    // refresh, because paint must never block on IPC; `None` inside the pair is
    // a cached failure and is reported as one rather than shown as zero.
    pub place_stats: Vec<super::info_cache::DirWalk>,
    // The pointer over the window, and the control or row under it.
    pub hover: super::hover::Hover,
    // The plugged-in stick as the drive service last sent it, and how many
    // ticks to let the service be after a call it did not answer.
    pub stick: super::stick_poll::StickCard,
    // A large file being copied a slice at a time on the ticks, so the
    // window answers and the footer says how far it has got.
    pub copy: Option<super::copy_vfs::FileCopy>,
    // A search under way, a page on each tick, so its hits appear as they
    // are found and Esc stops it between two pages.
    pub search: Option<super::screen_search::Search>,
    // A file a program in front asked for, while the person picks it here
    // and while its bytes go to or from that program (pick.rs).
    pub pick: super::pick::Pick,
}
