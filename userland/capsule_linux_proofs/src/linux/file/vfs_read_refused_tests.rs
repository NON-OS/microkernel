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

//! A read the device failed is named for what it is all the way up: vfs
//! answers EIO (`capsule_vfs/src/store/fdtable/read.rs`), the client says
//! input/output error (`app_skeleton/src/clients/vfs/errmsg.rs`), and every
//! other refusal stays the one read failure the apps already word.

use super::vfs_errmsg::{errmsg, read_refused};

#[test]
fn a_failed_device_read_is_an_input_output_error() {
    assert_eq!(read_refused(-5), "input/output error");
    assert_eq!(read_refused(-5), errmsg(-5));
}

#[test]
fn every_other_refusal_is_a_failed_read() {
    for status in [0, -2, -9, -13, -22, -90, -117] {
        assert_eq!(read_refused(status), "vfs read failed", "{status}");
    }
}

#[test]
fn both_client_reads_name_the_refusal() {
    let whole = include_str!("../../../../app_skeleton/src/clients/vfs/read_file.rs");
    assert!(whole.contains("err = Some(super::errmsg::read_refused(status));"));
    let stream = include_str!("../../../../app_skeleton/src/clients/vfs/stream_read.rs");
    assert!(stream.contains("return Err(super::errmsg::read_refused(status));"));
}
