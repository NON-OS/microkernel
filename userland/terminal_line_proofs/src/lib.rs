// NONOS Operating System (AGPL-3.0-or-later)
//! Host proofs for the terminal line editor. Includes the real capsule source
//! via `#[path]` so the code under test is the code that ships.

// The network choice of the person, mapped once (nonos_route_choice).
#[path = "../../route_choice/src/choice.rs"]
pub mod route_choice;

// The capsule sources are no_std and reach the heap through `alloc`.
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

// The command language core of the nonos_shell library (shell_core.rs).
mod shell_core;
pub use shell_core::{command, edit, flags, flags_inner, util};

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
pub mod paste;
pub mod procs;
mod shell;
pub mod tab_path;
pub mod term_search;
pub mod theme;

pub use filters::{input, tree_render};
pub use handed::{handed_cadence, handed_parse, handed_pick};
pub use help::{
    help_layout, help_lines, help_pages, hint_sets, receipt_own, tool_list, wrap_words,
};
pub use input_line::{cooked, cooked_kill, expand, line, line_chars, line_window, select};
pub use jobs::{
    agentproof_job, box_app, box_hold, box_log, box_missing, box_screen, install_follow,
    kill_target,
};
pub use jobs::{linux_frames, pkg_handoff, tool_argv, tool_busy, tool_service};
pub use neighbours::{cadence, goto_line, quick_open};
pub use network::{
    direct_gate, direct_only, exchange_wait, git_ask, offline_gate, with_credential,
};
pub use paint::{ansi, box_arms, fetch_arch, fetch_banner, shade};
pub use shell::{dev_start, open_name, parse, redirect, statements, suggest, tool_admit};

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

pub mod palette;

// The left rail: where its lists sit in the scrolled column, which control a
// point lands on, the pointer over it, the lists painter and the column
// height. The telemetry painters read the samples of the kernel and stay out.
pub mod layout;
#[path = "../../capsule_terminal/src/layout/rows.rs"]
pub mod layout_rows;

// The palette, the text grid and the rail, mounted by topic.
mod palette_src;
pub use palette_src::{
    entry, filter, geom, palette_paint, palette_ptr, palette_view, state, state_edit, verbs,
};
mod grid_src;
pub use grid_src::{
    constants, fetch_palette, find_bar, find_view, footer, geometry, header, metrics,
};
mod rail_src;
pub use rail_src::{
    rail_column, rail_geom, rail_lists, rail_nav, rail_ptr, rail_scroll, rail_spot, rail_text,
};

#[cfg(test)]
pub use filters::{count, grep_paint, text};
#[cfg(test)]
use help::help_rows;

#[cfg(test)]
mod suites;
#[cfg(test)]
mod tables;
#[cfg(test)]
pub(crate) use suites::{find_boxes, palette_boxes, rail_boxes, strip_boxes};

// Which keys typed in the terminal's world go to the shell.
#[path = "../../capsule_terminal/src/world/typed.rs"]
pub mod world_typed;
#[cfg(test)]
mod world_typed_tests;

/// Whether the street is shaded while the Terminal is behind another window.
#[path = "../../capsule_terminal/src/world/rest_rule.rs"]
pub mod world_rest;
#[cfg(test)]
mod world_rest_tests;
