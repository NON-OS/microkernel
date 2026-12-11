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

//! A durable invalidation and payload must precede boot volume publication.

#[path = "common/entropy.rs"]
mod entropy;
#[path = "common/files.rs"]
mod files;
#[path = "common/keep_disk.rs"]
mod keep_disk;
#[path = "common/mem_disk.rs"]
mod mem_disk;
#[path = "common/newer.rs"]
mod newer;
use nonos_disk::{update, BlockSink, SinkError, StoreImage, MIN_DISK_SECTORS};

struct FlushTrace {
    disk: mem_disk::MemDisk,
    written: Vec<u64>,
    flushed: Vec<usize>,
    block_flush: Option<usize>,
}

impl BlockSink for FlushTrace {
    fn capacity_sectors(&mut self) -> Result<u64, SinkError> {
        self.disk.capacity_sectors()
    }

    fn write_at(&mut self, lba: u64, data: &[u8]) -> Result<(), SinkError> {
        self.written.push(lba);
        self.disk.write_at(lba, data)
    }

    fn read_at(&mut self, lba: u64, out: &mut [u8]) -> Result<(), SinkError> {
        self.disk.read_at(lba, out)
    }

    fn flush(&mut self) -> Result<(), SinkError> {
        self.flushed.push(self.written.len());
        if self.block_flush == Some(self.flushed.len()) {
            return Err(SinkError(-5));
        }
        self.disk.flush()
    }
}

#[test]
fn an_update_flushes_invalidation_and_payload_before_publication() {
    check_update(None);
}

#[test]
fn an_update_refuses_to_continue_when_an_ordering_flush_fails() {
    check_update(Some(1));
    check_update(Some(2));
}

fn check_update(block_flush: Option<usize>) {
    let (disk, found) = keep_disk::installed(MIN_DISK_SECTORS, StoreImage::empty(), 2);
    let mut sink = FlushTrace { disk, written: Vec::new(), flushed: Vec::new(), block_flush };
    let f = newer::newer();
    let image = files::image(&f);
    let result =
        update(&mut sink, &found, &image, StoreImage::empty(), entropy::ENTROPY, &mut |_| {});
    let l = found.layout;

    assert_eq!(sink.written[..2], [l.esp.first, l.store.first]);
    assert_eq!(sink.flushed[0], 2);
    if block_flush == Some(1) {
        assert!(result.is_err());
        assert_eq!(sink.written.len(), 2);
        return;
    }
    let before_publication = sink.flushed[1];
    assert!(before_publication > 2);
    assert!(!sink.written[2..before_publication].contains(&l.esp.first));
    if block_flush == Some(2) {
        assert!(result.is_err());
        assert_eq!(sink.written.len(), before_publication);
        return;
    }
    assert!(result.is_ok());
    assert_eq!(sink.written[before_publication..], [l.esp.first]);
    assert_eq!(sink.flushed.len(), 3);
    assert_eq!(sink.flushed[2], sink.written.len());
}
