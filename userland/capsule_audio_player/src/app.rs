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

//! The window of the player: the state it holds and the constants it is
//! built with. Each part of its work is a child module, so starting, input, the
//! queue, ticks and painting each read on their own.

extern crate alloc;

use alloc::string::String;
use nonos_audio_proto::MasterVolume;

use crate::library::{Library, Queue, Track};
use crate::model::TrackMeta;
use crate::track::Loading;
use crate::transport::Transport;
use crate::ui::{Frame, UiState};
use crate::waveform::Waveform;

const WINDOW_ID: u32 = 0x5245_534E;
const WINDOW_W: u32 = 1440;
const WINDOW_H: u32 = 900;
const INPUT_MASK: u32 = (1 << 0) | (1 << 3) | (1 << 4) | (1 << 5);
const FRAME_TICKS: u32 = 5;
/// How long after the last track ends its stream is given back: the server
/// still holds up to 0x4000 samples (170 ms at 48 kHz) of it to play out,
/// and closing drops them.
const DRAIN_MS: i64 = 500;
/// Time one tick may spend reading tags.
const TAG_MS: i64 = 12;
/// How often the window asks the audio service for the system volume.
const MASTER_EVERY_MS: i64 = 2_000;
/// How often a window with a download running and nothing playing ticks.
const FETCH_TICK_MS: i64 = 200;

mod fetched;
mod focus_key;
mod input;
mod keys;
mod open_arg;
mod paint;
mod pointer;
mod queue;
mod service;
mod start;
mod tick;
mod window;

pub struct PlayerApp {
    transport: Transport,
    meta: TrackMeta,
    waveform: Waveform,
    library: Library,
    queue: Queue,
    shuffle: bool,
    repeat: bool,
    ui: UiState,
    frame: Frame,
    ticks: u32,
    dims: (u32, u32),
    retries: u8,
    /// When an empty library may next be listed, on the uptime clock
    /// (library/rescan_gap.rs).
    rescan_ms: i64,
    /// Why the selected track would not load, shown until another loads.
    trouble: Option<&'static str>,
    /// The track being read and decoded, a tick at a time (`loading.rs`).
    loading: Option<Loading>,
    /// A track handed over from outside the /audio library (`open_arg.rs`),
    /// playing in place of those of the queue: kept apart so the library and the
    /// the indices of the queue stay those of /audio.
    outside: Option<Track>,
    /// When to next ask the desktop shell for a handed-over file.
    arg_due_ms: i64,
    /// When to give the stream back, once play has ended with nothing after.
    release_ms: Option<i64>,
    /// The line of the download as last painted, so a tick repaints only when it
    /// moves on (`fetched.rs`).
    fetch_line: String,
    /// Every link asked for, and where each stands (`fetch/list.rs`).
    downloads: crate::fetch::list::Downloads,
    /// The row the download worker is on.
    fetching: Option<u32>,
    /// The master volume of the system as the audio service last said it; None
    /// while the service has not answered, when the gain of the player
    /// stands in (`volume.rs`).
    master: Option<MasterVolume>,
    /// When to ask for it again, so a change made with the volume keys
    /// shows on the slider.
    master_due_ms: i64,
}
