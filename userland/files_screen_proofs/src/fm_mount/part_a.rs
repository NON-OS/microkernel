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

// Part A of the file manager modules, in name order, as rustfmt keeps
// them; split only to keep each file short.

#[path = "../../../capsule_file_manager/src/fm/app.rs"]
pub mod app;
#[path = "../../../capsule_file_manager/src/fm/browse_hit.rs"]
pub mod browse_hit;
#[path = "../../../capsule_file_manager/src/fm/chip.rs"]
pub mod chip;
#[path = "../../../capsule_file_manager/src/fm/clipboard.rs"]
pub mod clipboard;
#[path = "../../../capsule_file_manager/src/fm/clipboard_paste.rs"]
pub mod clipboard_paste;
#[path = "../../../capsule_file_manager/src/fm/copy_job.rs"]
pub mod copy_job;
#[path = "../../../capsule_file_manager/src/fm/copy_vfs.rs"]
pub mod copy_vfs;
#[path = "../../../capsule_file_manager/src/fm/crumbs.rs"]
pub mod crumbs;
#[path = "../../../capsule_file_manager/src/fm/disk.rs"]
pub mod disk;
#[path = "../../../capsule_file_manager/src/fm/duplicate.rs"]
pub mod duplicate;
#[path = "../../../capsule_file_manager/src/fm/entries.rs"]
pub mod entries;
#[path = "../../../capsule_file_manager/src/fm/event.rs"]
pub mod event;
#[path = "../../../capsule_file_manager/src/fm/event_actions.rs"]
pub mod event_actions;
#[path = "../../../capsule_file_manager/src/fm/event_browse.rs"]
pub mod event_browse;
#[path = "../../../capsule_file_manager/src/fm/event_click.rs"]
pub mod event_click;
#[path = "../../../capsule_file_manager/src/fm/event_crumb.rs"]
pub mod event_crumb;
#[path = "../../../capsule_file_manager/src/fm/event_dispatch.rs"]
pub mod event_dispatch;
#[path = "../../../capsule_file_manager/src/fm/event_forward.rs"]
pub mod event_forward;
#[path = "../../../capsule_file_manager/src/fm/event_head.rs"]
pub mod event_head;
#[path = "../../../capsule_file_manager/src/fm/event_mode.rs"]
pub mod event_mode;
#[path = "../../../capsule_file_manager/src/fm/event_modes.rs"]
pub mod event_modes;
#[path = "../../../capsule_file_manager/src/fm/event_move.rs"]
pub mod event_move;
#[path = "../../../capsule_file_manager/src/fm/event_open.rs"]
pub mod event_open;
#[path = "../../../capsule_file_manager/src/fm/event_parent.rs"]
pub mod event_parent;
#[path = "../../../capsule_file_manager/src/fm/event_query.rs"]
pub mod event_query;
#[path = "../../../capsule_file_manager/src/fm/event_side.rs"]
pub mod event_side;
#[path = "../../../capsule_file_manager/src/fm/event_undo.rs"]
pub mod event_undo;
#[path = "../../../capsule_file_manager/src/fm/favorite_toggle.rs"]
pub mod favorite_toggle;
#[path = "../../../capsule_file_manager/src/fm/favorites.rs"]
pub mod favorites;
#[path = "../../../capsule_file_manager/src/fm/field_paste.rs"]
pub mod field_paste;
#[path = "../../../capsule_file_manager/src/fm/file_color.rs"]
pub mod file_color;
#[path = "../../../capsule_file_manager/src/fm/file_ext.rs"]
pub mod file_ext;
#[path = "../../../capsule_file_manager/src/fm/file_kind.rs"]
pub mod file_kind;
#[path = "../../../capsule_file_manager/src/fm/filetype.rs"]
pub mod filetype;
#[path = "../../../capsule_file_manager/src/fm/filter.rs"]
pub mod filter;
#[path = "../../../capsule_file_manager/src/fm/fmt_time.rs"]
pub mod fmt_time;
#[path = "../../../capsule_file_manager/src/fm/full_words.rs"]
pub mod full_words;
#[path = "../../../capsule_file_manager/src/fm/grid_card.rs"]
pub mod grid_card;
#[path = "../../../capsule_file_manager/src/fm/grid_geom.rs"]
pub mod grid_geom;
#[path = "../../../capsule_file_manager/src/fm/header_bar.rs"]
pub mod header_bar;
#[path = "../../../capsule_file_manager/src/fm/header_hit.rs"]
pub mod header_hit;
#[path = "../../../capsule_file_manager/src/fm/header_layout.rs"]
pub mod header_layout;
#[path = "../../../capsule_file_manager/src/fm/header_nav.rs"]
pub mod header_nav;
#[path = "../../../capsule_file_manager/src/fm/header_slots.rs"]
pub mod header_slots;
#[path = "../../../capsule_file_manager/src/fm/help.rs"]
pub mod help;
#[path = "../../../capsule_file_manager/src/fm/help_pages.rs"]
pub mod help_pages;
#[path = "../../../capsule_file_manager/src/fm/home_cat_geom.rs"]
pub mod home_cat_geom;
#[path = "../../../capsule_file_manager/src/fm/home_cat_paint.rs"]
pub mod home_cat_paint;
#[path = "../../../capsule_file_manager/src/fm/home_cats.rs"]
pub mod home_cats;
#[path = "../../../capsule_file_manager/src/fm/home_count.rs"]
pub mod home_count;
#[path = "../../../capsule_file_manager/src/fm/home_date.rs"]
pub mod home_date;
#[path = "../../../capsule_file_manager/src/fm/home_geom.rs"]
pub mod home_geom;
#[path = "../../../capsule_file_manager/src/fm/home_hit.rs"]
pub mod home_hit;
#[path = "../../../capsule_file_manager/src/fm/home_rows.rs"]
pub mod home_rows;
#[path = "../../../capsule_file_manager/src/fm/home_stor_geom.rs"]
pub mod home_stor_geom;
#[path = "../../../capsule_file_manager/src/fm/home_stor_text.rs"]
pub mod home_stor_text;
#[path = "../../../capsule_file_manager/src/fm/home_storage.rs"]
pub mod home_storage;
