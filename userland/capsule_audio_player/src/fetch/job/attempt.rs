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

//! The download from first try to last: the part file opened, each
//! end of a connection acted on (a redirect, a resume, a refusal), and the
//! whole file checked as audio and moved into the music folder.

extern crate alloc;

use alloc::string::String;
use alloc::vec::Vec;

use nonos_app_skeleton::clients::vfs::{self, VfsStream, VfsWriter};
use nonos_download::{audio_start, Audio, DlUrl};
use nonos_route_link::Route;

use super::head::fetch;
use super::{Step, LEAD, TRIES};
use crate::fetch::name::{file_name, free_path, MUSIC_DIR};
use crate::fetch::said::*;
use crate::fetch::{set_done, set_stage, Stage};

pub(super) fn attempt(pid: u32, mut url: DlUrl, part: &str) -> Result<String, &'static str> {
    let route = match Route::chosen() {
        Route::Down(_) => return Err(NO_NETWORK),
        r => r,
    };
    crate::fetch::set_route(route.name());
    for dir in ["/tmp", "/home", "/home/nonos", MUSIC_DIR] {
        let _ = vfs::mkdir(pid, dir.as_bytes());
    }
    let mut file = VfsWriter::reopen(pid, part.as_bytes()).map_err(|_| NO_ROOM)?;
    // What came before, for the audio check, which reads the start of the file.
    let mut lead: Vec<u8> = Vec::new();
    if file.written() > 0 {
        let mut s = VfsStream::open(pid, part.as_bytes()).map_err(|_| NO_ROOM)?;
        lead = s.read_window(0, LEAD as u32).map_err(|_| NO_ROOM)?;
        set_done(file.written());
    }
    let mut redirects = 0u8;
    let mut tries = 0u32;
    let mut total = None;
    let outcome = loop {
        if crate::fetch::cancelled() {
            break Err(CANCELLED);
        }
        match fetch(route, &url, &mut file, &mut lead, &mut total, redirects) {
            Step::Redirect(next) => {
                redirects += 1;
                url = next;
            }
            Step::Whole => break Ok(()),
            Step::Dropped => {
                tries += 1;
                if tries >= TRIES {
                    break Err(DROPPED);
                }
                set_stage(Stage::Resuming);
            }
            Step::Refuse(why) => break Err(why),
        }
    };
    let ext = outcome.and_then(|()| check(pid, part, &lead, file.written()));
    drop(file);
    let ext = ext?;
    let name = file_name(&url.target, ext);
    let dest = free_path(&name, |p| vfs::stat(pid, p.as_bytes()).is_ok());
    if vfs::rename(pid, part.as_bytes(), dest.as_bytes()).is_err() {
        return Err(NO_FOLDER);
    }
    Ok(dest)
}

/// The whole file read as audio: its extension, or the refusal. A tag too
/// large for the lead is followed into the file to its first frame.
fn check(pid: u32, part: &str, lead: &[u8], written: u64) -> Result<&'static str, &'static str> {
    set_stage(Stage::Checking);
    if written == 0 {
        return Err(EMPTY);
    }
    let mut verdict = audio_start(lead, 0);
    if let Audio::ReadFrom(at) = verdict {
        if at as u64 >= written {
            return Err(not_audio("a file with an ID3 tag but no MP3 audio after it"));
        }
        let mut s = VfsStream::open(pid, part.as_bytes()).map_err(|_| NO_ROOM)?;
        let want = (written - at as u64).min(8192) as u32;
        let tail = s.read_window(at as u64, want).map_err(|_| NO_ROOM)?;
        verdict = audio_start(&tail, at);
    }
    match verdict {
        Audio::Mp3 { .. } => Ok("mp3"),
        Audio::Wav => Ok("wav"),
        Audio::Not(kind) => Err(not_audio(kind)),
        Audio::Short | Audio::ReadFrom(_) => Err(not_audio("")),
    }
}
