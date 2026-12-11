// NONOS Operating System (AGPL-3.0-or-later)
//! The text grid mounts: the find bar and its view, the header and footer,
//! the metrics at a zoom, the insets and where the grid falls in a window,
//! and the splash banner colours.

#[path = "../../capsule_terminal/src/paint/constants.rs"]
pub mod constants;
#[path = "../../capsule_terminal/src/paint/fetch_palette.rs"]
pub mod fetch_palette;
#[path = "../../capsule_terminal/src/paint/vt/find_bar.rs"]
pub mod find_bar;
#[path = "../../capsule_terminal/src/paint/find_view.rs"]
pub mod find_view;
#[path = "../../capsule_terminal/src/paint/footer.rs"]
pub mod footer;
#[path = "../../capsule_terminal/src/paint/geometry.rs"]
pub mod geometry;
#[path = "../../capsule_terminal/src/paint/header.rs"]
pub mod header;
#[path = "../../capsule_terminal/src/paint/metrics.rs"]
pub mod metrics;
