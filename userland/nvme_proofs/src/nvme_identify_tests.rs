// NONOS Operating System (AGPL-3.0-or-later)
//! Tests that the identify and SMART pages are read field by field from the
//! offsets the NVMe base specification gives.

// The identify pages and the health log a controller writes, read field by field
// from their specified offsets.

use crate::admin::{ControllerIdentity, NamespaceIdentity, SmartHealth};
use crate::nvme_tests::{fill, le128, le16, le32, le64};

// The identify controller page: 4096 device-controlled bytes. Every field is
// read from its NVMe 2.0 offset in little-endian order, and parsing never
// panics on any contents.

#[test]
fn identify_controller_reads_every_field_from_its_spec_offset() {
    let mut page = [0u8; 4096];
    for seed in 1..2_000u64 {
        fill(&mut page, seed);
        let id = ControllerIdentity::parse(&page);
        assert_eq!(id.vendor_id, le16(&page, 0x00));
        assert_eq!(id.subsystem_vendor_id, le16(&page, 0x02));
        assert_eq!(id.serial, page[0x04..0x18]);
        assert_eq!(id.model, page[0x18..0x40]);
        assert_eq!(id.firmware, page[0x40..0x48]);
        assert_eq!(id.mdts, page[0x4d]);
        assert_eq!(id.version, le32(&page, 0x50));
        assert_eq!(id.optional_admin, le16(&page, 0x100));
        assert_eq!(id.sq_entry_size, page[0x200]);
        assert_eq!(id.cq_entry_size, page[0x201]);
        assert_eq!(id.namespace_count, le32(&page, 0x204));
        assert_eq!(id.optional_nvm, le16(&page, 0x208));
        assert_eq!(id.volatile_write_cache, page[0x20d]);
    }
}

// The identify namespace page: the format index (FLBAS) selects one of 16
// LBA-format slots, so a hostile device steers which bytes are read. For every
// slot the reads stay at the slot's spec offset, the block size is a power of
// two or zero (an absurd shift yields zero rather than a wrapped shift), and
// the formatted-count increment saturates instead of wrapping.

#[test]
fn identify_namespace_is_faithful_for_every_lba_format_slot() {
    let mut page = [0u8; 4096];
    for seed in 1..2_000u64 {
        fill(&mut page, seed);
        for flbas in 0..16u8 {
            page[0x1a] = (page[0x1a] & 0xf0) | flbas;
            let ns = NamespaceIdentity::parse(7, &page);
            let slot = 0x80 + (flbas as usize) * 4;
            assert_eq!(ns.nsid, 7);
            assert_eq!(ns.size_lba, le64(&page, 0x00));
            assert_eq!(ns.capacity_lba, le64(&page, 0x08));
            assert_eq!(ns.used_lba, le64(&page, 0x10));
            assert_eq!(ns.format_index, flbas);
            assert_eq!(ns.metadata_size, le16(&page, slot));
            let shift = page[slot + 2];
            if shift < 32 {
                assert_eq!(ns.lba_size, 1u32 << shift);
            } else {
                assert_eq!(ns.lba_size, 0, "an out-of-range shift must not wrap");
            }
            assert!(ns.lba_size == 0 || ns.lba_size.is_power_of_two());
            assert_eq!(ns.formatted_lba_count, page[0x19].saturating_add(1));
            assert!(ns.formatted_lba_count >= 1);
        }
    }
}

// The SMART / health log page: 512 device-controlled bytes, fields up to
// 128 bits wide. Parsing never panics and every counter comes from its
// spec offset.

#[test]
fn smart_health_reads_every_field_from_its_spec_offset() {
    let mut page = [0u8; 512];
    for seed in 1..2_000u64 {
        fill(&mut page, seed);
        let h = SmartHealth::parse(&page);
        assert_eq!(h.critical_warning, page[0]);
        assert_eq!(h.temperature_kelvin, le16(&page, 1));
        assert_eq!(h.available_spare, page[3]);
        assert_eq!(h.available_spare_threshold, page[4]);
        assert_eq!(h.percentage_used, page[5]);
        assert_eq!(h.endurance_group_warning, page[6]);
        assert_eq!(h.data_units_read, le128(&page, 32));
        assert_eq!(h.data_units_written, le128(&page, 48));
        assert_eq!(h.host_read_commands, le128(&page, 64));
        assert_eq!(h.host_write_commands, le128(&page, 80));
        assert_eq!(h.controller_busy_time, le128(&page, 96));
        assert_eq!(h.power_cycles, le128(&page, 112));
        assert_eq!(h.power_on_hours, le128(&page, 128));
        assert_eq!(h.unsafe_shutdowns, le128(&page, 144));
        assert_eq!(h.media_errors, le128(&page, 160));
        assert_eq!(h.error_log_entries, le128(&page, 176));
        assert_eq!(h.warning_temp_time, le32(&page, 192));
        assert_eq!(h.critical_temp_time, le32(&page, 196));
    }
}

#[test]
fn temperature_conversion_is_the_kelvin_offset() {
    let mut page = [0u8; 512];
    page[1..3].copy_from_slice(&310u16.to_le_bytes());
    assert_eq!(SmartHealth::parse(&page).temperature_celsius(), 37);
    page[1..3].copy_from_slice(&0u16.to_le_bytes());
    assert_eq!(SmartHealth::parse(&page).temperature_celsius(), -273);
}
