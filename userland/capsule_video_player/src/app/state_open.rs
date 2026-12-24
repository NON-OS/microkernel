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
//! Opening the film the window was given: its head and index read through
//! the vfs, the frame buffer sized for it, and the clock set where the film
//! was left in this window.

use nonos_avi::AviFile;
use nonos_libc::{mk_getpid, mk_uptime_ms};

use super::{VideoApp, HEADER_MAX};
use crate::player::{frame_size, Clock, Source};

impl VideoApp {
    pub(in crate::app) fn ensure_open(&mut self) {
        if self.opened {
            return;
        }
        self.opened = true;
        if let Err(e) = self.open() {
            self.status = Some(e);
            self.playing = false;
        }
    }

    fn open(&mut self) -> Result<(), &'static str> {
        let mut source = Source::open(mk_getpid(), self.path.as_bytes())?;
        let head = source.read_header(HEADER_MAX)?;
        // A film longer than the head keeps its index past it; read that
        // apart rather than refuse the file (`nonos_avi::AviFile::parse_parts`).
        let file = match AviFile::parse(&head) {
            Ok(file) => file,
            Err(_) => {
                let idx1 = source.read_index(&head)?;
                AviFile::parse_parts(&head, &idx1).map_err(|_| "not a playable avi")?
            }
        };
        let upf = file.header.micro_sec_per_frame;
        let start = self.start_frame(file.index.len() as u32, upf);
        // The header's size is the file's own claim: held to the frames the
        // player plays before the buffer for one is reserved.
        let pixels =
            frame_size::pixels(file.video.width, file.video.height).ok_or("frame too large")?;
        self.frame.try_reserve(pixels).map_err(|_| "frame too large")?;
        self.frame.resize(pixels, 0xff00_0000);
        // Opened where it was left in this window, if it was.
        self.clock = Clock::new(mk_uptime_ms(), Clock::new(0, 0, upf).pts_ms(start), upf);
        self.next = start;
        self.force_decode = true;
        self.source = Some(source);
        self.file = Some(file);
        Ok(())
    }
}
