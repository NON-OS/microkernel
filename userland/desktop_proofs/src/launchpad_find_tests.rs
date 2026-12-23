// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! A Launchpad search finds an app by any part of its label, case folded,
//! and the Editor by the name it gives itself, Docs, as well.

use crate::launchpad_find::found;

#[test]
fn a_search_finds_by_label_or_the_other_name() {
    assert!(found(b"Editor", ""), "nothing typed shows every entry");
    assert!(found(b"Editor", "edit"));
    assert!(found(b"Editor", "DOCS"));
    assert!(found(b"Editor", "doc"));
    assert!(!found(b"Files", "docs"), "the other name is the Editor's alone");
    assert!(!found(b"Editor", "docsx"));
    assert!(found(b"Image Viewer", "view"));
    assert!(!found(b"Music", "musics"));
}
