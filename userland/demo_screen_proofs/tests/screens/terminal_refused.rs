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

//! What a person reads when a program `nonos dev run` started was refused,
//! as the Terminal writes it once the program ended (jobs/dev_refused_end.rs)
//! and paints it in the shell, held to the pictures in tests/goldens: the network its
//! manifest may ask for, with the grant to type; the keyboard and mouse its
//! manifest does not ask for, with the line to add first; and two refusals at
//! once in a smaller window. A refusal no grant would undo leaves the screen
//! as an end with no refusal leaves it.

use demo_screen_proofs::refused::ended;
use demo_screen_proofs::term::Terminal;
use nonos_app_skeleton::{App, InputEvent, InputKind, KEY_BACKSPACE};
use nonos_libc::show;

use super::frame::shoot;
use super::golden::check;
use super::modes::DRIVERS;
use super::shot::Shot;

/// Capability bits, as abi/caps.toml numbers them.
const CORE_EXEC: u64 = 1;
const IPC: u64 = 1 << 3;
const MEMORY: u64 = 1 << 4;
const NETWORK: u64 = 1 << 2;
const CRYPTO: u64 = 1 << 5;
const SURFACE_CREATE: u64 = 1 << 12;
const GRAPHICS: u64 = 0xF << 11;
const INPUT_CONSUMER: u64 = 1 << 36;
/// What `run` and `talk to system services` hold, as an app's needs.
const NEEDS: u64 = CORE_EXEC | MEMORY | IPC;
const PID: u32 = 7;

/// A service refused to `PID`, as send_caps.rs writes the line.
fn refused(service: &str, needs: u64) -> String {
    format!("[CAP-DENY] pid={PID} ipc to {service} needs caps {needs:#x}, holds {NEEDS:#x}\n")
}

fn key(code: u32) -> InputEvent {
    InputEvent {
        kind: InputKind::KeyDown,
        flags: 0,
        code,
        x: 0,
        y: 0,
        delta_x: 0,
        delta_y: 0,
        timestamp_ns: 0,
    }
}

/// The shell at `w` x `h` after `hello` ended with `tail`.
fn drawn(w: u32, h: u32, optional: u64, tail: &str) -> Shot {
    show(w, h, DRIVERS[0]);
    let mut term = Terminal::new();
    // A key typed in the street steps into the shell; the line is left empty.
    for code in [u32::from(b'x'), KEY_BACKSPACE] {
        term.on_event(key(code));
        (0..4).for_each(|_| _ = term.on_tick());
    }
    ended(&mut term, "hello", NEEDS, optional, PID, tail.as_bytes());
    // The ticks after a job ends, as the runner gives them.
    (0..4).for_each(|_| _ = term.on_tick());
    let shot = shoot(&mut term, w, h);
    Shot { w: shot.at.width, h: shot.at.height, px: shot.pixels }
}

/// Rows `from` to `to` of `shot`: those the refusal lines and the prompt
/// fall in, below the title and the header, which other goldens hold, and
/// above the empty body, the same in every case.
fn band(shot: &Shot, from: u32, to: u32) -> Shot {
    let px = shot.px[(shot.w * from) as usize..(shot.w * to) as usize].to_vec();
    Shot { w: shot.w, h: to - from, px }
}

#[test]
fn a_refused_dev_app_is_named_with_what_it_wanted_and_how_to_allow_it() {
    let _alone = super::frame::alone();
    let tail =
        format!("[BOOT] up\n{}[APP] hello: no network\n", refused("net.sockets", IPC | NETWORK));
    let shot = drawn(1920, 1080, NETWORK, &tail);
    assert!(shot.px != drawn(1920, 1080, NETWORK, "").px, "the grant is shown");
    check("terminal_refused_grant", &band(&shot, 92, 184));

    let tail = refused("input.router", IPC | INPUT_CONSUMER);
    let shot = drawn(1920, 1080, NETWORK, &tail);
    assert!(shot.px != drawn(1920, 1080, NETWORK, "").px, "the manifest line is shown");
    check("terminal_refused_manifest", &band(&shot, 92, 184));

    let tail = [refused("net.sockets", IPC | NETWORK), refused("compositor", IPC | SURFACE_CREATE)]
        .concat();
    let shot = drawn(1280, 720, NETWORK | GRAPHICS, &tail);
    assert!(shot.px != drawn(1280, 720, NETWORK, "").px, "both are shown");
    check("terminal_refused_two", &band(&shot, 72, 156));
}

#[test]
fn a_refusal_no_grant_undoes_leaves_the_screen_as_it_was() {
    let _alone = super::frame::alone();
    let tail = [refused("keyring", IPC | CRYPTO), refused("net.sockets", IPC)].concat();
    let said = drawn(1920, 1080, NETWORK, &tail);
    let quiet = drawn(1920, 1080, NETWORK, "");
    assert!(said.px == quiet.px, "a refusal no grant undoes is left to the log");
}
