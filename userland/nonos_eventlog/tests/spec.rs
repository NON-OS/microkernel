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
//! abi/event_log.toml and this crate say the same thing: the same header
//! and record head sizes, chain domain, seal stretch and limits; the same
//! kinds under the same numbers and sources; and the body of each kind, as the
//! table lists its fields, is exactly as long as the code writes it.

mod common;
mod spec_table;

use nonos_eventlog::*;
use spec_table::{fixed_len, get, number, offset, snake, table};

#[test]
fn the_framing_is_the_tables() {
    let t = table();
    assert_eq!(get(&t, "", "version"), VERSION.to_string());
    assert_eq!(get(&t, "", "magic").as_bytes(), MAGIC);
    assert_eq!(number(&get(&t, "header", "size_bytes")) as usize, HEADER_LEN);
    assert_eq!(number(&get(&t, "record_head", "size_bytes")) as usize, RECORD_HEAD_LEN);
    assert_eq!(get(&t, "chain", "domain").as_bytes(), CHAIN_DOMAIN);
    assert_eq!(number(&get(&t, "chain", "seal_every")), SEAL_EVERY);
    assert_eq!(number(&get(&t, "limits", "max_text")) as usize, MAX_TEXT);
    assert_eq!(number(&get(&t, "limits", "max_body")) as usize, MAX_BODY);
}

#[test]
fn every_kind_is_in_the_table_under_its_number_and_source() {
    let t = table();
    let listed = t.keys().filter(|(s, k)| s.starts_with("kinds.") && k == "number").count();
    assert_eq!(listed, KINDS.len(), "the table lists a kind the code lacks");
    for k in KINDS {
        let section = format!("kinds.{}", snake(k));
        assert_eq!(number(&get(&t, &section, "number")), k as u64, "{section}");
        let source = format!("{:?}", k.source()).to_lowercase();
        assert_eq!(number(&get(&t, "sources", &source)), k.source() as u64, "{section}");
    }
}

#[test]
fn every_body_is_as_long_as_the_table_says() {
    let t = table();
    let mut samples = common::every_kind();
    let fork = Fork { parent: [1; 16], parent_seq: 2, parent_chain: [3; 32] };
    samples.extend([Event::Seal([4; 32]), Event::Fork(fork)]);
    for e in samples {
        let k = e.kind().unwrap();
        let (fixed, has_text) = fixed_len(&get(&t, &format!("kinds.{}", snake(k)), "body"));
        let mut body = Vec::new();
        e.encode_body(&mut body).unwrap();
        let text = e.text().map_or(0, str::len);
        assert_eq!(has_text, e.text().is_some(), "{k:?}");
        assert_eq!(body.len(), fixed + text, "{k:?}");
    }
}

#[test]
fn the_header_and_record_head_fields_sit_at_the_tables_offsets() {
    let t = table();
    let mut bytes = Vec::new();
    common::HEADER.encode(&mut bytes);
    let at = offset(&t, "header", "log_id");
    assert_eq!(bytes[at..at + 16], common::HEADER.log_id);
    let at = offset(&t, "header", "start_ms");
    assert_eq!(bytes[at..at + 8], common::HEADER.start_ms.to_le_bytes());
    let head = RecordHead { seq: 1, t_ms: 2, kind: 3, source: 4, len: 5 };
    let mut bytes = Vec::new();
    head.encode(&mut bytes);
    for (field, value) in [("t_ms", 2u64), ("kind", 3), ("source", 4), ("len", 5)] {
        assert_eq!(bytes[offset(&t, "record_head", field)], value as u8, "{field}");
    }
}
