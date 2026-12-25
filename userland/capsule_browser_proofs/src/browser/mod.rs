// NONOS Operating System (AGPL-3.0-or-later)
//! The module tree of the engine, compiled from the source of the capsule:
//! each mount points at the real mod.rs, so the proofs hold the one list of
//! what the engine is made of, never a copy of it that drifts.

#[path = "../../../capsule_browser/src/browser/css/mod.rs"]
pub mod css;
#[path = "../../../capsule_browser/src/browser/dom/mod.rs"]
pub mod dom;
#[path = "../../../capsule_browser/src/browser/event/dom_print.rs"]
pub mod dom_print;
#[path = "../../../capsule_browser/src/browser/fonts/mod.rs"]
pub mod fonts;
#[path = "../../../capsule_browser/src/browser/html/mod.rs"]
pub mod html;
#[path = "../../../capsule_browser/src/browser/layout/mod.rs"]
pub mod layout;
#[path = "../../../capsule_browser/src/browser/omnibox/mod.rs"]
pub mod omnibox;
#[path = "../../../capsule_browser/src/browser/reader/mod.rs"]
pub mod reader;
#[path = "../../../capsule_browser/src/browser/shell/mod.rs"]
pub mod shell;
#[path = "../../../capsule_browser/src/browser/paint/tokens/mod.rs"]
pub mod tokens;
#[path = "../../../capsule_browser/src/browser/ui/mod.rs"]
pub mod ui;
#[path = "../../../capsule_browser/src/browser/url/mod.rs"]
pub mod url;
/* The toolbar controls and its route badge, drawn from shared widgets
 * with no window state, so the proofs press what they paint. */
#[path = "../../../capsule_browser/src/browser/paint/toolbar"]
pub mod toolbar {
    pub mod address;
    pub mod badge;
    pub mod buttons;
    pub mod look;
}
/* The tab strip and the sidebar rows, likewise. */
#[path = "../../../capsule_browser/src/browser/paint/tabbar"]
pub mod tabbar {
    pub mod marks;
    pub mod strip;
}
#[path = "../../../capsule_browser/src/browser/paint/sidebar"]
pub mod sidebar {
    pub mod brand;
    pub mod look;
    pub mod nav;
    pub mod paint;
}
/* The buttons of the settings page, likewise, from what they show. */
#[path = "../../../capsule_browser/src/browser/paint/settings"]
pub mod settings {
    pub mod caption;
    pub mod controls;
    pub mod field;
    pub mod look;
}
/* The reader settings card, likewise, from the settings of the reader. */
#[path = "../../../capsule_browser/src/browser/paint/reader"]
pub mod reader_card {
    pub mod controls;
    pub mod panel;
}
/* The list pages and the Tabs page, from the shell they show, with the
 * letter tiles they draw and the clipping those use. */
#[path = "../../../capsule_browser/src/browser/paint/pages"]
pub mod pages {
    pub mod body;
    pub mod bookmarks;
    pub mod cells;
    pub mod downloads;
    pub mod group_head;
    pub mod group_pills;
    pub mod header;
    pub mod history;
    pub mod look;
    pub mod pill_row;
    pub mod pills;
    pub mod rows;
    pub mod sites;
    pub mod tab_chip;
    pub mod tab_grid;
    pub mod tab_head;
}
#[path = "../../../capsule_browser/src/browser/paint/start"]
pub mod start {
    pub mod badge;
    pub mod card;
    pub mod fav_list;
    pub mod favorites;
    pub mod shortcut_data;
    pub use fav_list::{tile_color, tile_letter};
    pub use favorites::letter_tile;
}
/* A text document painted line by line, apart from the tab. */
#[path = "../../../capsule_browser/src/browser/paint/clip.rs"]
pub mod clip;
#[path = "../../../capsule_browser/src/browser/paint/doc_paint.rs"]
pub mod doc_paint;
/* One line of field text, as the address field draws its own. */
#[path = "../../../capsule_browser/src/browser/paint/field_text.rs"]
pub mod field_text;
/* The painters name their siblings under `paint`, as the capsule lays
 * them out. */
pub mod paint {
    pub use super::field_text::{field_text, marked_text, FieldInk};
    pub use super::{clip, pages, sidebar, start, tokens};
}

/* js keeps its mirror: the interpreter modules under test are private to the
 * capsule and nothing outside the engine has cause to reach them. */
pub mod event;
pub mod image;
pub mod js;
pub mod manifest;

#[path = "../../../capsule_browser/src/browser/net/recv_pending.rs"]
pub mod recv_pending;

/* The fetch machine: its socket calls behind a trait, its TLS the real one. */
#[path = "../../../capsule_browser/src/browser/cookie/mod.rs"]
pub mod cookie;
pub mod fetch;
#[path = "../../../capsule_browser/src/browser/http/mod.rs"]
pub mod http;
#[path = "../../../capsule_browser/src/browser/mem_room.rs"]
pub mod mem_room;
pub mod net;
#[cfg(test)]
#[path = "../../../capsule_browser/src/browser/proxy/said.rs"]
mod said;
#[cfg(test)]
mod said_tests;
pub use tls_proofs as tls13;
#[path = "../../../capsule_browser/src/browser/fetch/enqueue_css/sheet.rs"]
pub mod sheet;
