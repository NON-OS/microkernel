// NONOS Operating System (AGPL-3.0-or-later)
//! Host proofs for the terminal line editor. Includes the real capsule source
//! via `#[path]` so the code under test is the code that ships.

// The capsule sources are no_std and reach the heap through `alloc`. Declaring
// it here lets them compile unchanged against the host std.
// The network choice of the person, mapped once (nonos_route_choice).
#[path = "../../route_choice/src/choice.rs"]
pub mod route_choice;

extern crate alloc;

/// The module layout of the capsule, mirrored so its sources compile unchanged.
/// Everything under here is either the real file or the one constant the
/// capsule reads from its own dimensions.
pub mod term;

// Declared at the crate root: a `#[path]` inside nested inline modules
// resolves against the directory those modules imply, not against this file.
#[path = "../../capsule_terminal/src/term/scrollback/mod.rs"]
pub mod scrollback;
#[cfg(test)]
mod scrollback_fed_tests;

#[path = "../../capsule_terminal/src/term/util/format_u64.rs"]
pub mod fmt_u64;

// The command LANGUAGE core now ships in the nonos_shell library; these mounts
// drive the real files of the library, so the proofs still exercise the code that
// ships. The moved files name their helpers by the crate paths of the library
// (`crate::flags`, `crate::util`), so those are provided here at the proof
// crate root for the mounts to resolve against.
#[path = "../../nonos_shell/src/flags/mod.rs"]
pub mod flags_inner;

pub use crate::flags_inner as flags;

#[path = "../../nonos_shell/src/util/is_space.rs"]
mod util_is_space;
#[path = "../../nonos_shell/src/util/format_u64.rs"]
mod util_format_u64;

pub mod util {
    pub use crate::util_format_u64::format_u64;
    pub use crate::util_is_space::is_space;
}

pub mod command {
    pub use crate::flags_inner as flags;
}

/// `qwen` pure parts and their proofs.
pub mod qwen;

// The mounts by topic, each group with its tests. The capsule sources name one
// another by `crate::` paths, so every mount is re-exported here under the
// name it had at the root.
mod filters;
mod handed;
mod help;
mod input_line;
mod jobs;
pub mod market;
mod neighbours;
pub mod neofetch;
mod network;
pub mod paint;
pub mod term_search;
mod shell;
pub mod theme;

pub use filters::{input, tree_render};
pub use handed::{handed_cadence, handed_parse, handed_pick};
pub use help::{help_layout, help_pages, hint_sets, receipt_own, tool_list};
pub use input_line::{cooked, cooked_kill, expand, line, line_chars, line_window, select};
pub use jobs::{
    agentproof_job, box_app, box_hold, box_log, box_missing, box_screen, install_follow, kill_target,
};
pub use jobs::{linux_frames, pkg_handoff, tool_argv, tool_busy, tool_service};
pub use neighbours::{cadence, goto_line, quick_open};
pub use network::{direct_gate, direct_only, exchange_wait, git_ask, offline_gate, with_credential};
pub use paint::{ansi, box_arms, fetch_arch, fetch_banner, shade};
pub use shell::{parse, redirect, statements, suggest, tool_admit};

// The themes of the terminal, System worked out from the OS theme, and the
// ground a search match takes in each, by the names the proofs use.
pub use theme::{found as theme_found, profiles as theme_profiles};
pub use theme::{system as theme_system, types as theme_types};

// The titlebar strip: where each control sits, which one a point lands on,
// what the pointer over it lights, and the painter that draws it.
#[path = "../../capsule_terminal/src/paint/strip.rs"]
pub mod strip;
#[path = "../../capsule_terminal/src/paint/strip_ptr.rs"]
pub mod strip_ptr;
#[path = "../../capsule_terminal/src/paint/strip_spot.rs"]
pub mod strip_spot;
#[path = "../../capsule_terminal/src/paint/tab_bar.rs"]
pub mod tab_bar;

// The command palette: the entries a query keeps, the shared menu that draws
// them, the pointer over it, and the painter.
#[path = "../../capsule_terminal/src/palette/entry.rs"]
pub mod entry;
#[path = "../../capsule_terminal/src/palette/filter.rs"]
pub mod filter;
#[path = "../../capsule_terminal/src/palette/geom.rs"]
pub mod geom;
pub mod palette;
#[path = "../../capsule_terminal/src/paint/palette.rs"]
pub mod palette_paint;
#[path = "../../capsule_terminal/src/paint/palette_ptr.rs"]
pub mod palette_ptr;
#[path = "../../capsule_terminal/src/paint/palette_view.rs"]
pub mod palette_view;
#[path = "../../capsule_terminal/src/palette/state.rs"]
pub mod state;
#[path = "../../capsule_terminal/src/palette/state_edit.rs"]
pub mod state_edit;
#[path = "../../capsule_terminal/src/palette/verbs.rs"]
pub mod verbs;

#[path = "../../capsule_terminal/src/paint/vt/find_bar.rs"]
pub mod find_bar;
#[path = "../../capsule_terminal/src/paint/find_view.rs"]
pub mod find_view;
#[path = "../../capsule_terminal/src/paint/footer.rs"]
pub mod footer;
#[path = "../../capsule_terminal/src/paint/header.rs"]
pub mod header;

// The left rail: where its lists sit in the scrolled column, which control a
// point lands on, the pointer over it, the lists painter and the column
// height. The telemetry painters read the samples of the kernel and stay out.
#[path = "../../capsule_terminal/src/layout/rows.rs"]
pub mod layout_rows;
pub mod layout;

// The text grid of the body: its metrics at a zoom, its insets, and where it falls
// in a window; and the splash banner and colour swatches.
#[path = "../../capsule_terminal/src/paint/constants.rs"]
pub mod constants;
#[path = "../../capsule_terminal/src/paint/metrics.rs"]
pub mod metrics;
#[path = "../../capsule_terminal/src/paint/geometry.rs"]
pub mod geometry;
#[path = "../../capsule_terminal/src/paint/fetch_palette.rs"]
pub mod fetch_palette;
#[path = "../../capsule_terminal/src/paint/rail_column.rs"]
pub mod rail_column;
#[path = "../../capsule_terminal/src/paint/rail_geom.rs"]
pub mod rail_geom;
#[path = "../../capsule_terminal/src/paint/rail_lists.rs"]
pub mod rail_lists;
#[path = "../../capsule_terminal/src/paint/rail_nav.rs"]
pub mod rail_nav;
#[path = "../../capsule_terminal/src/paint/rail_ptr.rs"]
pub mod rail_ptr;
#[path = "../../capsule_terminal/src/paint/rail_scroll.rs"]
pub mod rail_scroll;
#[path = "../../capsule_terminal/src/paint/rail_spot.rs"]
pub mod rail_spot;
#[path = "../../capsule_terminal/src/paint/rail_text.rs"]
pub mod rail_text;

#[cfg(test)]
pub use filters::{count, grep_paint, text};
#[cfg(test)]
use help::help_rows;

#[cfg(test)]
mod chrome_band_tests;
#[cfg(test)]
mod find_bar_tests;
#[cfg(test)]
mod find_boxes;
#[cfg(test)]
mod found_tests;
#[cfg(test)]
mod grid_scale_tests;
#[cfg(test)]
mod palette_boxes;
#[cfg(test)]
mod palette_kind_tests;
#[cfg(test)]
mod palette_menu_tests;
#[cfg(test)]
mod palette_ptr_tests;
#[cfg(test)]
mod palette_wash_tests;
#[cfg(test)]
mod rail_boxes;
#[cfg(test)]
mod rail_paint_tests;
#[cfg(test)]
mod rail_ptr_tests;
#[cfg(test)]
mod rail_scroll_tests;
#[cfg(test)]
mod rail_spot_tests;
#[cfg(test)]
mod strip_boxes;
#[cfg(test)]
mod strip_hover_tests;
#[cfg(test)]
mod strip_tests;
#[cfg(test)]
mod tables;
