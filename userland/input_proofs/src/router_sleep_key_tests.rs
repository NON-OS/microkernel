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

//! The sleep button's key, which the kernel posts on the lid's path when
//! the button is pressed, goes to the desktop shell whatever has focus,
//! down and up, for the shell to say on screen that NONOS does not sleep;
//! the code is the one app_skeleton names and the kernel posts.

use nonos_libc::{INPUT_KIND_KEY_DOWN, INPUT_KIND_KEY_UP};

use crate::clients::world;
use crate::route::shell_keys::{is_shell_key, KEY_BRIGHTNESS_DOWN, KEY_SLEEP};
use crate::router_desk::*;
use crate::router_tests::router_lid_key_tests::skeleton;

const A: u32 = 20;
const POWER_KEY: &str = include_str!("../../../src/hardware/broker/acpi/power_key.rs");
const EVENT: &str = include_str!("../../../src/syscall/microkernel/acpi/event.rs");

#[test]
fn the_sleep_code_follows_brightness_and_is_the_one_the_kernel_posts() {
    assert_eq!(KEY_SLEEP, KEY_BRIGHTNESS_DOWN + 1);
    assert_eq!(KEY_SLEEP, skeleton::KEY_SLEEP);
    assert!(is_shell_key(KEY_SLEEP));
    assert!(POWER_KEY.contains("pub const KEY_SLEEP: u32 = 0x1309;"), "the kernel's code");
    let flat: String = EVENT.chars().filter(|c| !c.is_whitespace()).collect();
    let button = flat.find("Event::SleepButton=>{").expect("the sleep button's arm");
    let posts = flat[button..].find("sleep_key()").expect("the key is not posted");
    let next = flat[button..].find("Event::Lid(").expect("the next arm");
    assert!(posts < next, "the key is posted outside the sleep button's arm");
}

#[test]
fn the_sleep_key_goes_to_the_shell_while_a_window_has_focus() {
    let mut ctx = desk(800, 600);
    window(&mut ctx, A, (0, 0, 300, 300));
    world::set_focus(A);
    key_down(&mut ctx, KEY_SLEEP, 0);
    key_up(&mut ctx, KEY_SLEEP, 0);
    let rx = sent();
    assert_eq!(of_kind(&rx, INPUT_KIND_KEY_DOWN), [(SHELL, KEY_SLEEP)]);
    assert_eq!(of_kind(&rx, INPUT_KIND_KEY_UP), [(SHELL, KEY_SLEEP)]);
    assert!(rx.iter().all(|r| r.pid != A), "the focused window saw the sleep key: {rx:?}");
}
