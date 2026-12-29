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

//! Which boot apps wait to be opened: below the bound each app of the list
//! waits and nothing else does, at the bound every app starts at boot, and
//! each one named opens through the instance queue under a boot name init
//! really starts.

use crate::proofs::proofs_4::open_rule::{boot_name, waits_to_open, ON_OPEN, ROOM_BYTES};

fn init_text(dir: &str) -> String {
    let root =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../src/userspace/init").join(dir);
    let mut text = String::new();
    let mut stack = vec![root];
    while let Some(dir) = stack.pop() {
        for entry in std::fs::read_dir(&dir).expect("readable").flatten() {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
            } else if path.extension().is_some_and(|e| e == "rs") && !path.ends_with("open_rule.rs")
            {
                text.push_str(&std::fs::read_to_string(&path).expect("readable"));
            }
        }
    }
    text
}

#[test]
fn short_of_memory_the_apps_started_to_be_ready_wait_to_be_opened() {
    for (name, _) in ON_OPEN {
        assert!(waits_to_open(name, ROOM_BYTES - 1), "{name} waits below the bound");
        assert!(waits_to_open(name, 0), "{name} waits with nothing free");
        assert!(!waits_to_open(name, ROOM_BYTES), "{name} starts at boot at the bound");
    }
    for name in [
        "compositor",
        "wm",
        "desktop_shell",
        "input_router",
        "wallpaper",
        "login",
        "keyring",
        "vfs",
        "app_store",
        "image_viewer",
        "app_nonos_wallet",
        "app_linux",
        "app_city",
    ] {
        assert!(!waits_to_open(name, 0), "{name} never waits to be opened");
    }
}

#[test]
fn each_app_that_waits_opens_through_the_queue_under_a_boot_name() {
    let queue = init_text("instance_spawn");
    let plan = init_text("spawn_plan");
    for (name, service) in ON_OPEN {
        assert!(queue.contains(&format!("\"{service}\" =>")), "{service} opens no window instance");
        assert!(plan.contains(&format!("\"{name}\"")), "{name} is not a name init boots");
        assert_eq!(boot_name(service), Some(name));
    }
    assert_eq!(boot_name("app.store"), None);
    assert_eq!(boot_name("app.nonos_wallet"), None);
}
