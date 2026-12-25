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

use alloc::format;
use alloc::string::String;

use super::dl_words::next;
use super::downloads::{counts, human_bytes};
use super::types::{DlState, Download, Kept};

/// How this session's downloads stand, for the start page: how many were
/// saved and how many failed.
pub fn count_line(list: &[Download]) -> String {
    match counts(list) {
        [0, _, _] => String::from("Downloads: none yet"),
        [_, saved, 0] => format!("Downloads: {} saved", saved),
        [_, saved, failed] => format!("Downloads: {} saved, {} failed", saved, failed),
    }
}

/// One download as a line: the file it is being or was saved as, with its
/// size once saved, or why it was not and what to do.
pub fn status_line(d: &Download) -> String {
    match &d.state {
        DlState::Saving => format!("Saving {}", d.name),
        DlState::Saved => {
            format!("Saved {} ({}) in {FOLDER}{}", d.name, human_bytes(d.bytes), until(d.kept))
        }
        DlState::Failed(why) => format!("{} not saved: {}. {}.", d.name, why, next(why)),
    }
}

/// The folder a download is saved in (save_dl.rs `DIR`).
pub const FOLDER: &str = "/home/Downloads";
/// What a row says of a download the disk keeps.
pub const SAVED: &str = "Saved to /home/Downloads";

/// What a saved row says of where its file is: in the Downloads folder,
/// or there until shutdown on a boot that keeps nothing on disk.
pub fn kept_words(kept: Kept) -> &'static str {
    match kept {
        Kept::Disk => SAVED,
        Kept::ThisBoot => "Saved until shutdown",
    }
}

/* The status line's end for a file the disk does not keep. */
fn until(kept: Kept) -> &'static str {
    match kept {
        Kept::Disk => "",
        Kept::ThisBoot => " until this computer shuts down: this boot keeps nothing on disk",
    }
}
