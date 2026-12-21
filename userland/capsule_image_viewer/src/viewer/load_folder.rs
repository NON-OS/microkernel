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
//! The ink of the duration beside a command block.
//! The images beside the one opened, in name order, for stepping through
//! (load).

use alloc::string::{String, ToString};
use alloc::vec::Vec;
use nonos_app_skeleton::clients::vfs::list_paths;

use crate::viewer::ext;
use crate::viewer::says::decode_reason;
use crate::viewer::state::ViewerState;

pub(super) fn build_dir(st: &mut ViewerState, path: &str) {
    let (dir, _file) = split_parent(path);
    let paths = match list_paths(st.owner_pid, dir.as_bytes()) {
        Ok(paths) => paths,
        Err(e) => {
            // The image is still shown and still counted; only stepping is
            // lost, and the window says why rather than hiding the buttons.
            st.dir = alloc::vec![String::from(path)];
            st.idx = 0;
            if st.status.is_empty() {
                st.status = String::from("Previous and next are not available: ");
                st.status.push_str(decode_reason(e));
            }
            return;
        }
    };
    let mut imgs: Vec<String> = Vec::new();
    for p in paths {
        let Some(rest) = p.strip_prefix(dir.as_str()) else { continue };
        if rest.is_empty() || rest.contains('/') {
            continue;
        }
        if ext::is_codec_image(p.as_bytes()) {
            imgs.push(p);
        }
    }
    imgs.sort();
    // The listing can miss the file that was just opened (a name the filter
    // does not take as an image); it is still the one on screen.
    let idx = match imgs.iter().position(|p| p == path) {
        Some(i) => i,
        None => {
            imgs.push(String::from(path));
            imgs.len() - 1
        }
    };
    st.idx = idx;
    st.dir = imgs;
}

fn split_parent(path: &str) -> (String, String) {
    match path.rfind('/') {
        Some(i) => (path[..=i].to_string(), path[i + 1..].to_string()),
        None => ("/".to_string(), path.to_string()),
    }
}
